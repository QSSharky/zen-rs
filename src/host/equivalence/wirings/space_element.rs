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
//! INTEGRATION-121 (slice 2) extends the same file with the
//! scroll-to-tab lifecycle + the actions/popup + the rename/pins +
//! the collapsible-pins mirror cluster: the SIXTEEN DONE queue
//! rows — the TWELVE main ports (Q2540/Q2541/Q2542/Q2545/
//! Q2548-Q2554/Q2562) + the FOUR nsZenCollapsiblePins cluster
//! rows (Q2516 connectedCallback + the THREE mirror stubs
//! Q2517/Q2518/Q2521) — 61 trace cells. The f64 discipline
//! ARRIVES HERE (slice 1 carried none): the anchor/visibility
//! operands ride the MARKER strings («nan»/«inf»/«-inf»); the
//! PORT owns the js_round/js_px rendering. The mirror stubs ride
//! their RUST observable — the divergence from the JS originals
//! is RECORDED in the slice, NOT fixed.
//!
//! INTEGRATION-122 (slice 3 — the FAMILY-CLOSING slice) extends
//! the same file with the paste-and-search cluster + the
//! gradient/theme styles + the markup constant + the move-tabs
//! popup opener: the TEN DONE queue rows (Q2522/Q2555-Q2561/
//! Q2563/Q2564) — 34 trace cells. NO f64 class (the ports carry
//! strings + bools + u64 handles); the PURE ports (markup,
//! preview_clipboard) ride their VALUE in the result with ZERO
//! legs; the astral/NEL classes of the preview cap are NOT traced
//! (a new character class in the repo — the safe-set discipline;
//! pinned at the port phase B127 P5f/P5k, the -0 precedent:
//! documented, NOT traced). This slice CLOSES the ZenSpace.mjs
//! family: 42/42 ports, 45/45 queue rows.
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
//! The f64 discipline: slice 1 carried NO f64 operand (the ports
//! are strings + bools + u64 handles — no MARKER decode needed);
//! slice 2 ARRIVES the f64 class (the MARKER decode; the PORT owns
//! the js_round/js_px rendering — see the header above).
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
use crate::zen::spaces::collapsible_pins::nsZenCollapsiblePins;
use crate::zen::spaces::space_element::{
    active, add_event_listener, anchor_scroll_to_tab, can_offer_scroll_to_tab,
    check_pins_existence, clear_theme_styles, connected_callback, disconnected_callback,
    dispatch_event_from_scrollbox, follow_own_overflow, handle_event, handle_popup_hidden,
    has_collapsed_pinned_tabs, has_pinned_tabs, hide_scroll_to_tab, inherited_attributes, markup,
    move_tab_to_button_markup, new_tab_button, offer_new_tab_paste_and_search, on_actions_command,
    on_gradient_cache_changed, on_indicator_rename_finished, on_key, on_selected_tab_visibility,
    open_move_tabs_to_workspace_panel, overflows, preview_clipboard, scroll_to_tab_button,
    set_active, setup_new_tab_paste_and_search, setup_scroll_to_selected_tab, show_scroll_to_tab,
    tab_pin_callback, unwatch_new_tab_paste_modifier, update_overflow,
    watch_new_tab_paste_modifier, watch_selected_tab, workspace_uuid, NewTabWatchListener,
    PasteAndSearchListener, PopupHiddenListener, ScrollToTabAnimOpts, ScrollToTabKeyframes,
    ScrollToTabListener, SpaceCustomEvent, SpaceEventEffect, SpaceEventSite, ThemeGradient,
    VisibilityEntry,
};
use crate::zen::spaces::Workspace;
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

// ================================================================
// the B121 wire functions (slice 2 — the scroll-to-tab lifecycle +
// the actions/popup + the rename/pins + the collapsible-pins
// mirror cluster: 16 ports, 61 trace cells). The f64 discipline
// ARRIVES HERE (slice 1 carried none): the anchor/visibility
// operands ride the MARKER strings («nan»/«inf»/«-inf»); the PORT
// owns the js_round/js_px rendering (the wire only DECODES the
// f64 facts and passes them as (f64, f64) tuples). The
// collapsible-pins mirror stubs (Q2517/Q2518/Q2521) ride their
// RUST observable — the divergence from the JS originals is
// RECORDED in the slice, NOT fixed.
// ================================================================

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

/// The observer-callback box (the new_observer seam payload — the
/// IntersectionObserver callback taking the entry slice) — the type
/// alias keeps the wire's captured-handler field and closure
/// parameter OFF the clippy::type_complexity lint (the
/// selector_ops ListenerBox precedent).
type TabObserverCallback = Box<dyn Fn(&[u64]) + 'static>;

/// The animate digest leg — the keyframes + opts rendered to the
/// colon-joined form (the transform strings ride AS-IS, the
/// opacity pair the Rust Display form: 0.0 -> «0», 1.0 -> «1»).
fn animate_digest_leg(
    button: u64,
    keyframes: &ScrollToTabKeyframes,
    opts: ScrollToTabAnimOpts,
) -> String {
    let (variant, opt_fields) = match opts {
        ScrollToTabAnimOpts::Spring {
            bounce,
            visual_duration,
        } => ("Spring", format!("{bounce}:{visual_duration}")),
        ScrollToTabAnimOpts::EaseIn { duration } => ("EaseIn", format!("{duration}")),
    };
    format!(
        "animate_scroll_to_tab:{button}:{variant}:{opt_fields}:{}>{}:{}>{}",
        keyframes.transform.0, keyframes.transform.1, keyframes.opacity.0, keyframes.opacity.1
    )
}

/// The Q2545 #setupScrollToSelectedTab wiring — the listener
/// setup. The drive fact selects which phase the cell pins:
/// "setup" (the registration sequence + the FINAL follow()),
/// "click" (the CONSTRUCTED click handler — the canOffer guard
/// reads the selected tab AT CLICK TIME), "observer" (the
/// IntersectionObserver callback — entries.at(-1), EMPTY -> null).
/// The constructed-handler legs ride AFTER the registration
/// sequence (the port returns first, the wire drives the captured
/// box).
pub(in crate::host::equivalence) fn wire_space_element_setup_scroll_to_selected_tab(
    spec: &TraceSpec,
) -> Verdict {
    let drive = f_str(&spec.call, "drive");
    let button = f_u64(&spec.call, "button");
    let tab_container = f_u64(&spec.call, "tab_container");
    let scrollbox = f_u64(&spec.call, "scrollbox");
    let controller = f_u64(&spec.call, "controller");
    let observer = f_u64(&spec.call, "observer");
    // the click-path facts exist ONLY under the click drive (the
    // setup/observer cells carry no selected_tab / can_offer_result)
    let (selected_tab, can_offer_result) = if drive == "click" {
        (
            f_u64(&spec.call, "selected_tab"),
            f_bool(&spec.call, "can_offer_result"),
        )
    } else {
        (0, false)
    };
    let entries: Vec<u64> = match spec.call.get("entries") {
        None => Vec::new(),
        Some(v) => serde_json::from_value(v.clone())
            .unwrap_or_else(|_| panic!("the trace carries the entries array")),
    };
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let mut captured_click: Option<Box<dyn Fn() + 'static>> = None;
    let mut captured_observer: Option<TabObserverCallback> = None;
    setup_scroll_to_selected_tab(
        move || button,
        tab_container,
        scrollbox,
        move || controller,
        {
            let l = legs.clone();
            move |ctrl: u64| {
                l.borrow_mut().push(format!("set_listeners:{ctrl}"));
            }
        },
        {
            let l = legs.clone();
            let c = &mut captured_click;
            move |btn: u64, event: &str, handler: Box<dyn Fn() + 'static>, signal: u64| {
                l.borrow_mut()
                    .push(format!("add_click_listener:{btn}:{event}:{signal}"));
                *c = Some(handler);
            }
        },
        {
            let l = legs.clone();
            let t = selected_tab;
            move || {
                l.borrow_mut().push("read_selected_tab".to_string());
                t
            }
        },
        {
            let l = legs.clone();
            let r = can_offer_result;
            move |tab: u64| {
                l.borrow_mut()
                    .push(format!("can_offer_scroll_to_tab:{tab}"));
                r
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("handle_tab_select".to_string());
            }
        },
        {
            let l = legs.clone();
            let c = &mut captured_observer;
            let o = observer;
            move |callback: TabObserverCallback, sb: u64, threshold: f64| -> u64 {
                l.borrow_mut()
                    .push(format!("new_observer:{sb}:{threshold}"));
                *c = Some(callback);
                o
            }
        },
        {
            let l = legs.clone();
            move |obs: u64| {
                l.borrow_mut().push(format!("set_observer:{obs}"));
            }
        },
        {
            let l = legs.clone();
            move |opt: Option<u64>| {
                let rendered = opt
                    .map(|e| e.to_string())
                    .unwrap_or_else(|| "null".to_string());
                l.borrow_mut().push(format!("on_visibility:{rendered}"));
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("follow".to_string());
            }
        },
        {
            let l = legs.clone();
            move |target: u64, event: &str, listener: ScrollToTabListener, signal: u64| {
                let name = match listener {
                    ScrollToTabListener::TabSelectFollow => "TabSelectFollow",
                    ScrollToTabListener::FollowOwnOverflow => "FollowOwnOverflow",
                };
                l.borrow_mut()
                    .push(format!("add_listener:{target}:{event}:{name}:{signal}"));
            }
        },
    );
    // the CONSTRUCTED-handler drive (AFTER the registration sequence)
    if drive == "click" {
        if let Some(handler) = captured_click.take() {
            handler();
        }
    } else if drive == "observer" {
        if let Some(cb) = captured_observer.take() {
            cb(&entries);
        }
    }
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2548 disconnectedCallback wiring — the TWO optional-chained
/// effect seams in the pinned order (abort -> disconnect); each
/// field may be null on its own (the B126 unwatch ?.-precedent).
pub(in crate::host::equivalence) fn wire_space_element_disconnected_callback(
    spec: &TraceSpec,
) -> Verdict {
    let has_abort = f_bool(&spec.call, "has_abort");
    let has_disconnect = f_bool(&spec.call, "has_disconnect");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let abort_seam: Option<Box<dyn FnOnce()>> = if has_abort {
        Some(Box::new({
            let l = legs.clone();
            move || {
                l.borrow_mut()
                    .push("abort_scroll_to_tab_listeners".to_string());
            }
        }))
    } else {
        None
    };
    let disconnect_seam: Option<Box<dyn FnOnce()>> = if has_disconnect {
        Some(Box::new({
            let l = legs.clone();
            move || {
                l.borrow_mut()
                    .push("disconnect_tab_visibility_observer".to_string());
            }
        }))
    } else {
        None
    };
    disconnected_callback(abort_seam, disconnect_seam);
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2549 #watchSelectedTab wiring — the observer guard FIRST
/// (ZERO effects when absent); tab = canOffer(selected) ? selected
/// : null; the STRICT watched-tab change compare (on a change the
/// old tab is unobserved WHEN TRUTHY — the null-skip QUIRK — and
/// the visibility flag RESETS); then observe(tab) OR the
/// host-chained hide.
pub(in crate::host::equivalence) fn wire_space_element_watch_selected_tab(
    spec: &TraceSpec,
) -> Verdict {
    let has_observer = f_bool(&spec.call, "has_observer");
    let selected = f_u64(&spec.call, "selected");
    let can_offer = f_bool(&spec.call, "can_offer");
    let watched_tab = f_opt_u64(&spec.call, "watched_tab");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    watch_selected_tab(
        has_observer,
        selected,
        can_offer,
        watched_tab,
        {
            let l = legs.clone();
            move |tab: u64| {
                l.borrow_mut().push(format!("unobserve_tab:{tab}"));
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("mark_watched_not_visible".to_string());
            }
        },
        {
            let l = legs.clone();
            move |opt: Option<u64>| {
                let rendered = opt
                    .map(|e| e.to_string())
                    .unwrap_or_else(|| "null".to_string());
                l.borrow_mut().push(format!("set_watched_tab:{rendered}"));
            }
        },
        {
            let l = legs.clone();
            move |tab: u64| {
                l.borrow_mut().push(format!("observe_tab:{tab}"));
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("hide_scroll_to_tab".to_string());
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2550 #canOfferScrollToTab wiring — the SIX-condition
/// conjunction. The owner resolution getTabOrGlanceParent FIRES
/// FIRST and UNCONDITIONALLY (the :497 quirk); the conjunction
/// short-circuits IN ORDER (the field checks precede !!owner,
/// which precedes .hidden, the workspace-id STRICT compare, the
/// scrollbox seam — an id mismatch SKIPS the scrollbox seam;
/// getAttribute null NEVER equals the id).
pub(in crate::host::equivalence) fn wire_space_element_can_offer_scroll_to_tab(
    spec: &TraceSpec,
) -> Verdict {
    let tab = f_u64(&spec.call, "tab");
    let show_scroll_to_selected_tab = f_bool(&spec.call, "show_scroll_to_selected_tab");
    let element_id = f_str(&spec.call, "element_id");
    let attribute_present = f_bool(&spec.call, "attribute_present");
    let owner = f_opt_u64(&spec.call, "owner");
    let owner_hidden_result = f_bool(&spec.call, "owner_hidden_result");
    let owner_workspace_id = match spec.call.get("owner_workspace_id") {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_str()
                .unwrap_or_else(|| panic!("the trace carries the workspace-id string"))
                .to_string(),
        ),
    };
    let can_scroll_result = f_bool(&spec.call, "can_scroll_result");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = can_offer_scroll_to_tab(
        tab,
        show_scroll_to_selected_tab,
        &element_id,
        {
            let l = legs.clone();
            move |name: &str| {
                l.borrow_mut().push(format!("has_attribute:{name}"));
                attribute_present
            }
        },
        {
            let l = legs.clone();
            move |t: u64| {
                l.borrow_mut().push(format!("get_tab_or_glance_parent:{t}"));
                owner
            }
        },
        {
            let l = legs.clone();
            move |o: u64| {
                l.borrow_mut().push(format!("owner_hidden:{o}"));
                owner_hidden_result
            }
        },
        {
            let l = legs.clone();
            let wid = owner_workspace_id.clone();
            move |o: u64, attr: &str| {
                l.borrow_mut()
                    .push(format!("owner_get_attribute:{o}:{attr}"));
                wid.clone()
            }
        },
        {
            let l = legs.clone();
            move |o: u64| {
                l.borrow_mut().push(format!("can_scroll_to_element:{o}"));
                can_scroll_result
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2551 #onSelectedTabVisibility wiring — the entry?.
/// isIntersecting MARK fires FIRST (MARK-THEN-HIDE QUIRK — the
/// mark fires even though the guard hides right after; an ABSENT
/// entry short-circuits the mark); then the SIX-leg guard in
/// short-circuit order (any leg -> hide + return); the show path:
/// direction = bottom <= top ? "up" : "down" (the <= INCLUSIVE —
/// equality rides "up"); the icon src = getIcon(watchedTab) ?? ""
/// (nullish -> EMPTY).
pub(in crate::host::equivalence) fn wire_space_element_on_selected_tab_visibility(
    spec: &TraceSpec,
) -> Verdict {
    let glance_closing = f_bool(&spec.call, "glance_closing");
    let overflows = f_bool(&spec.call, "overflows");
    let can_offer = f_bool(&spec.call, "can_offer");
    let was_visible = f_bool(&spec.call, "was_visible");
    let watched_tab = f_u64(&spec.call, "watched_tab");
    let button = f_u64(&spec.call, "button");
    let icon = f_u64(&spec.call, "icon");
    let icon_src = match spec.call.get("icon_src") {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_str()
                .unwrap_or_else(|| panic!("the trace carries the icon-src string"))
                .to_string(),
        ),
    };
    let entry = match spec.call.get("entry") {
        None | Some(Value::Null) => None,
        Some(v) => Some(VisibilityEntry {
            is_intersecting: v["is_intersecting"]
                .as_bool()
                .unwrap_or_else(|| panic!("the trace carries the is_intersecting bool")),
            bounding_bottom: f64_from_call(v["bounding_bottom"].clone()),
            root_top: f64_from_call(v["root_top"].clone()),
        }),
    };
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    on_selected_tab_visibility(
        entry,
        glance_closing,
        overflows,
        can_offer,
        was_visible,
        watched_tab,
        button,
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("mark_watched_visible".to_string());
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("hide_scroll_to_tab".to_string());
            }
        },
        {
            let l = legs.clone();
            let i = icon;
            move |btn: u64, selector: &str| {
                l.borrow_mut().push(format!("query_icon:{btn}:{selector}"));
                i
            }
        },
        {
            let l = legs.clone();
            let src = icon_src.clone();
            move |t: u64| {
                l.borrow_mut().push(format!("get_icon:{t}"));
                src.clone()
            }
        },
        {
            let l = legs.clone();
            move |ic: u64, src: String| {
                l.borrow_mut().push(format!("set_icon_src:{ic}:{src}"));
            }
        },
        {
            let l = legs.clone();
            move |btn: u64, attr: &str, value: String| {
                l.borrow_mut()
                    .push(format!("set_attribute:{btn}:{attr}:{value}"));
            }
        },
        {
            let l = legs.clone();
            move |direction: String| {
                l.borrow_mut()
                    .push(format!("show_scroll_to_tab:{direction}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2552 #showScrollToTab wiring — the FIXED sequence: the
/// Q2553 anchor DIRECT chain FIRST; the seq POST-increment
/// (DISCARDED — fires EVEN on the wasShown leg); shown = true;
/// button.hidden = false; then the wasShown EARLY RETURN (no
/// animate, NO removeProperty) or the gReduceMotion leg (the
/// VERBATIM "transform"/"opacity" removeProperty pair); the
/// animation leg: from = ±10 by the STRICT direction === "up"
/// compare.
pub(in crate::host::equivalence) fn wire_space_element_show_scroll_to_tab(
    spec: &TraceSpec,
) -> Verdict {
    let direction = f_str(&spec.call, "direction");
    let was_shown = f_bool(&spec.call, "was_shown");
    let button = f_u64(&spec.call, "button");
    let reduce_motion = f_bool(&spec.call, "reduce_motion");
    let space_top = f64_from_call(spec.call["space_top"].clone());
    let space_bottom = f64_from_call(spec.call["space_bottom"].clone());
    let port_top = f64_from_call(spec.call["port_top"].clone());
    let port_bottom = f64_from_call(spec.call["port_bottom"].clone());
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    show_scroll_to_tab(
        &direction,
        was_shown,
        button,
        {
            let l = legs.clone();
            let st = space_top;
            let sb = space_bottom;
            move || {
                l.borrow_mut()
                    .push("get_bounds_without_flushing".to_string());
                (st, sb)
            }
        },
        {
            let l = legs.clone();
            let pt = port_top;
            let pb = port_bottom;
            move || {
                l.borrow_mut().push("get_scroll_client_rect".to_string());
                (pt, pb)
            }
        },
        {
            let l = legs.clone();
            move |btn: u64, prop: &str, value: String| {
                l.borrow_mut()
                    .push(format!("set_property:{btn}:{prop}:{value}"));
            }
        },
        {
            let l = legs.clone();
            move |shown: bool| {
                l.borrow_mut()
                    .push(format!("set_scroll_to_tab_shown:{shown}"));
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("bump_scroll_to_tab_seq".to_string());
            }
        },
        {
            let l = legs.clone();
            move |btn: u64, hidden: bool| {
                l.borrow_mut()
                    .push(format!("set_button_hidden:{btn}:{hidden}"));
            }
        },
        reduce_motion,
        {
            let l = legs.clone();
            move |btn: u64, prop: &str| {
                l.borrow_mut().push(format!("remove_property:{btn}:{prop}"));
            }
        },
        {
            let l = legs.clone();
            move |btn: u64, keyframes: ScrollToTabKeyframes, opts: ScrollToTabAnimOpts| {
                l.borrow_mut()
                    .push(animate_digest_leg(btn, &keyframes, opts));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2553 #anchorScrollToTab wiring — the FIXED sequence: the
/// element bounds FIRST, then the scrollbox scrollClientRect,
/// then the TWO CSS custom-property writes (the VERBATIM
/// --zen-scroll-to-tab-top / -bottom). The arithmetic: top =
/// port.top - space.top, bottom = space.bottom - port.bottom;
/// the PORT owns the rounding (js_round ties toward +inf) and the
/// template rendering (js_px: -0 -> «0px», NaN -> «NaNpx»,
/// inf -> «Infinitypx»).
pub(in crate::host::equivalence) fn wire_space_element_anchor_scroll_to_tab(
    spec: &TraceSpec,
) -> Verdict {
    let button = f_u64(&spec.call, "button");
    let space_top = f64_from_call(spec.call["space_top"].clone());
    let space_bottom = f64_from_call(spec.call["space_bottom"].clone());
    let port_top = f64_from_call(spec.call["port_top"].clone());
    let port_bottom = f64_from_call(spec.call["port_bottom"].clone());
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    anchor_scroll_to_tab(
        button,
        {
            let l = legs.clone();
            let st = space_top;
            let sb = space_bottom;
            move || {
                l.borrow_mut()
                    .push("get_bounds_without_flushing".to_string());
                (st, sb)
            }
        },
        {
            let l = legs.clone();
            let pt = port_top;
            let pb = port_bottom;
            move || {
                l.borrow_mut().push("get_scroll_client_rect".to_string());
                (pt, pb)
            }
        },
        {
            let l = legs.clone();
            move |btn: u64, prop: &str, value: String| {
                l.borrow_mut()
                    .push(format!("set_property:{btn}:{prop}:{value}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2554 #hideScrollToTab wiring — the !#scrollToTabShown
/// GUARD first (ZERO effects when not shown); shown = false; the
/// seq PRE-increment (CAPTURED for the .then guard); the
/// gReduceMotion leg (button.hidden = true, NO animate); the
/// animation leg: to = ±10 by the STRICT getAttribute("direction")
/// === "up" compare (the ABSENT attribute takes the +10 leg);
/// the REVERSED keyframes (scale 0.6); and the .then() STALE-SEQ
/// guard (the captured seq vs the CURRENT field — a mismatch
/// SKIPS button.hidden = true; the wire drives the captured
/// then-box AFTER the port returns).
pub(in crate::host::equivalence) fn wire_space_element_hide_scroll_to_tab(
    spec: &TraceSpec,
) -> Verdict {
    let is_shown = f_bool(&spec.call, "is_shown");
    let button = f_u64(&spec.call, "button");
    let reduce_motion = f_bool(&spec.call, "reduce_motion");
    let direction_attr = match spec.call.get("direction_attr") {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_str()
                .unwrap_or_else(|| panic!("the trace carries the direction string"))
                .to_string(),
        ),
    };
    let seq_after_preincrement = f_u64(&spec.call, "seq_after_preincrement");
    let current_seq = f_u64(&spec.call, "current_seq");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let mut captured_then: Option<Box<dyn FnOnce(u64) + 'static>> = None;
    hide_scroll_to_tab(
        is_shown,
        button,
        {
            let l = legs.clone();
            move |shown: bool| {
                l.borrow_mut()
                    .push(format!("set_scroll_to_tab_shown:{shown}"));
            }
        },
        {
            let l = legs.clone();
            let seq = seq_after_preincrement;
            move || {
                l.borrow_mut()
                    .push("preincrement_scroll_to_tab_seq".to_string());
                seq
            }
        },
        {
            let l = legs.clone();
            move |btn: u64, hidden: bool| {
                l.borrow_mut()
                    .push(format!("set_button_hidden:{btn}:{hidden}"));
            }
        },
        reduce_motion,
        {
            let l = legs.clone();
            let attr = direction_attr.clone();
            move |btn: u64| {
                l.borrow_mut()
                    .push(format!("get_attribute_direction:{btn}"));
                attr.clone()
            }
        },
        {
            let l = legs.clone();
            let c = &mut captured_then;
            move |btn: u64,
                  keyframes: ScrollToTabKeyframes,
                  opts: ScrollToTabAnimOpts,
                  then_box: Box<dyn FnOnce(u64) + 'static>| {
                l.borrow_mut()
                    .push(animate_digest_leg(btn, &keyframes, opts));
                *c = Some(then_box);
            }
        },
    );
    // the .then() STALE-SEQ guard drive (AFTER the port returns)
    if let Some(then_box) = captured_then.take() {
        then_box(current_seq);
    }
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2541 onActionsCommand wiring — the FIXED sequence:
/// stopPropagation FIRST, the popup resolve (getElementById
/// "zenWorkspaceMoreActions"), the "open"/"true" pair on BOTH the
/// event target AND the indicator, the "popuphidden" registration
/// (the Q2542 lambda identity), openPopup LAST with the SAME
/// target + the VERBATIM "after_start" anchor.
pub(in crate::host::equivalence) fn wire_space_element_on_actions_command(
    spec: &TraceSpec,
) -> Verdict {
    let event_target = f_u64(&spec.call, "event_target");
    let indicator = f_u64(&spec.call, "indicator");
    let popup = f_u64(&spec.call, "popup");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    on_actions_command(
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("stop_propagation".to_string());
            }
        },
        {
            let l = legs.clone();
            let p = popup;
            move |id: &str| {
                l.borrow_mut().push(format!("get_element_by_id:{id}"));
                p
            }
        },
        event_target,
        indicator,
        {
            let l = legs.clone();
            move |handle: u64, attr: &str, value: &str| {
                l.borrow_mut()
                    .push(format!("set_attribute:{handle}:{attr}:{value}"));
            }
        },
        {
            let l = legs.clone();
            move |pop: u64, event: &str, listener: PopupHiddenListener| {
                let name = match listener {
                    PopupHiddenListener::HandlePopupHidden => "HandlePopupHidden",
                };
                l.borrow_mut()
                    .push(format!("add_listener:{pop}:{event}:{name}"));
            }
        },
        {
            let l = legs.clone();
            move |pop: u64, target: u64, anchor: &str| {
                l.borrow_mut()
                    .push(format!("open_popup:{pop}:{target}:{anchor}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2542 handlePopupHidden wiring — the STRICT identity guard
/// event.target !== popup (ANY mismatch -> silence); the guard
/// pass removes "open" from BOTH the captured target AND the
/// indicator, then removes ITSELF from "popuphidden".
pub(in crate::host::equivalence) fn wire_space_element_handle_popup_hidden(
    spec: &TraceSpec,
) -> Verdict {
    let event_target = f_u64(&spec.call, "event_target");
    let popup = f_u64(&spec.call, "popup");
    let target = f_u64(&spec.call, "target");
    let indicator = f_u64(&spec.call, "indicator");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    handle_popup_hidden(
        event_target,
        popup,
        target,
        indicator,
        {
            let l = legs.clone();
            move |handle: u64, attr: &str| {
                l.borrow_mut()
                    .push(format!("remove_attribute:{handle}:{attr}"));
            }
        },
        {
            let l = legs.clone();
            move |pop: u64, event: &str, listener: PopupHiddenListener| {
                let name = match listener {
                    PopupHiddenListener::HandlePopupHidden => "HandlePopupHidden",
                };
                l.borrow_mut()
                    .push(format!("remove_listener:{pop}:{event}:{name}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2516 connectedCallback wiring (nsZenCollapsiblePins) —
/// the FIXED 3-effect sequence (NO guard): setAttribute("hidden",
/// "true") (the STRING "true"); the spaceElement field write
/// (parentElement); super.connectedCallback() (the nsZenFolder
/// base). The FREE fn port (the stub method in collapsible_pins.rs
/// is NOT touched — QUESTIONS #27).
pub(in crate::host::equivalence) fn wire_space_element_connected_callback(
    spec: &TraceSpec,
) -> Verdict {
    let element = f_u64(&spec.call, "element");
    let parent_element = f_u64(&spec.call, "parent_element");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    connected_callback(
        element,
        parent_element,
        {
            let l = legs.clone();
            move |el: u64, attr: &str, value: String| {
                l.borrow_mut()
                    .push(format!("set_attribute:{el}:{attr}:{value}"));
            }
        },
        {
            let l = legs.clone();
            move |parent: u64| {
                l.borrow_mut().push(format!("set_space_element:{parent}"));
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("super_connected_callback".to_string());
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2540 async onIndicatorRenameFinished(newName) wiring —
/// the STRICT newName === "" guard (ZERO effects; NO trim — " "
/// takes the FULL path); the main path: the workspace lookup, the
/// name MUTATION, the AWAIT save (linearized at the call —
/// QUESTIONS #28), the indicator name-element query (the VERBATIM
/// ".zen-current-workspace-indicator-name"), textContent = newName,
/// and the FIXED toast l10n id "zen-workspace-renamed-toast" (NOT
/// newName).
pub(in crate::host::equivalence) fn wire_space_element_on_indicator_rename_finished(
    spec: &TraceSpec,
) -> Verdict {
    let new_name = f_str(&spec.call, "new_name");
    let workspace_uuid = f_str(&spec.call, "workspace_uuid");
    let indicator = f_u64(&spec.call, "indicator");
    let workspace = f_u64(&spec.call, "workspace");
    let name_element = f_u64(&spec.call, "name_element");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    on_indicator_rename_finished(
        new_name.clone(),
        &workspace_uuid,
        indicator,
        {
            let l = legs.clone();
            let ws = workspace;
            move |uuid: &str| {
                l.borrow_mut().push(format!("find_workspace:{uuid}"));
                ws
            }
        },
        {
            let l = legs.clone();
            move |w: u64, name: String| {
                l.borrow_mut()
                    .push(format!("set_workspace_name:{w}:{name}"));
            }
        },
        {
            let l = legs.clone();
            move |w: u64| {
                l.borrow_mut().push(format!("save_workspace:{w}"));
            }
        },
        {
            let l = legs.clone();
            let ne = name_element;
            move |ind: u64, selector: &str| {
                l.borrow_mut()
                    .push(format!("query_indicator_name:{ind}:{selector}"));
                ne
            }
        },
        {
            let l = legs.clone();
            move |el: u64, name: String| {
                l.borrow_mut().push(format!("set_text_content:{el}:{name}"));
            }
        },
        {
            let l = legs.clone();
            move |l10n: String| {
                l.borrow_mut().push(format!("show_toast:{l10n}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2562 checkPinsExistence wiring — the STRICT > comparison
/// (EQUALITY lands in the ELSE leg). The greater leg WRITES
/// "haspinnedtabs"/"true"; the else leg REMOVES the attribute
/// FIRST then fires the collapsiblePins.collapsed = false
/// delegate SECOND.
pub(in crate::host::equivalence) fn wire_space_element_check_pins_existence(
    spec: &TraceSpec,
) -> Verdict {
    let children_length = f_u64(&spec.call, "children_length") as usize;
    let initial_count = f_u64(&spec.call, "initial_count") as usize;
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    check_pins_existence(
        move || children_length,
        initial_count,
        {
            let l = legs.clone();
            move |attr: &str, value: &str| {
                l.borrow_mut().push(format!("set_attribute:{attr}:{value}"));
            }
        },
        {
            let l = legs.clone();
            move |attr: &str| {
                l.borrow_mut().push(format!("remove_attribute:{attr}"));
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut()
                    .push("collapsible_pins_collapse_reset".to_string());
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2517 groupContainer MIRROR STUB wiring — the
/// nsZenCollapsiblePins stub returns the spaceElement field (NOT
/// pinnedTabsContainer / querySelector — the DIVERGENCE is
/// RECORDED, NOT fixed). The trace pins the RUST observable.
pub(in crate::host::equivalence) fn wire_space_element_group_container(
    spec: &TraceSpec,
) -> Verdict {
    let space_element = f_opt_u64(&spec.call, "space_element").map(|e| e as usize);
    let pins = nsZenCollapsiblePins { space_element };
    let answer = pins.group_container();
    let observed: Vec<String> = Vec::new();
    let answer_json = match answer {
        Some(handle) => Value::Number((handle as u64).into()),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer_json),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2518 groupStartElement MIRROR STUB wiring — the stub
/// returns the spaceElement field (NOT the querySelector result —
/// the DIVERGENCE is RECORDED, NOT fixed).
pub(in crate::host::equivalence) fn wire_space_element_group_start_element(
    spec: &TraceSpec,
) -> Verdict {
    let space_element = f_opt_u64(&spec.call, "space_element").map(|e| e as usize);
    let pins = nsZenCollapsiblePins { space_element };
    let answer = pins.group_start_element();
    let observed: Vec<String> = Vec::new();
    let answer_json = match answer {
        Some(handle) => Value::Number((handle as u64).into()),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer_json),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2521 toggle MIRROR STUB wiring — toggle() ->
/// set_collapsed(!collapsed()) = set_collapsed(true) -> the EMPTY
/// stub body -> ZERO observable (the divergence from the JS
/// setAttribute + super + _invalidateCachedVisibleTabs is
/// RECORDED, NOT fixed).
pub(in crate::host::equivalence) fn wire_space_element_toggle(spec: &TraceSpec) -> Verdict {
    let space_element = f_opt_u64(&spec.call, "space_element").map(|e| e as usize);
    let mut pins = nsZenCollapsiblePins { space_element };
    pins.toggle();
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// ================================================================
// INTEGRATION-122 (slice 3 — the paste-and-search cluster + the
// gradient/theme styles + the markup constant + the move-tabs
// popup opener; the TEN DONE ports, 34 cells)
// ================================================================

/// The Q2522 markup wiring — a PURE constant: the VERBATIM 2584-char
/// template rides as the result; ZERO legs (the b120
/// move_tab_to_button_markup precedent, 232 chars).
pub(in crate::host::equivalence) fn wire_space_element_markup(spec: &TraceSpec) -> Verdict {
    let answer = markup();
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::String(answer.to_string())),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2555 setupNewTabPasteAndSearch wiring — the TWO button
/// registrations in the pinned order (mouseenter -> EnterWatch,
/// mouseleave -> LeaveUnwatch); the button resolve rides NO leg
/// (the value-resolution convention); the lambda identities ride
/// the VERBATIM enum names.
pub(in crate::host::equivalence) fn wire_space_element_setup_new_tab_paste_and_search(
    spec: &TraceSpec,
) -> Verdict {
    let button = f_u64(&spec.call, "button");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    setup_new_tab_paste_and_search(move || button, {
        let l = legs.clone();
        move |btn: u64, event: &str, listener: PasteAndSearchListener| {
            let name = match listener {
                PasteAndSearchListener::EnterWatch => "EnterWatch",
                PasteAndSearchListener::LeaveUnwatch => "LeaveUnwatch",
            };
            l.borrow_mut()
                .push(format!("add_listener:{btn}:{event}:{name}"));
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2556 watchNewTabPasteModifier wiring — THE QUIRK: the
/// enter-leg offer FIRES FIRST (before the abort guard — an
/// existing watch still re-offs the modifier state); the guard
/// early-return rides the f_opt_u64 read (NO controller, NO
/// registrations); the fresh path pins the controller creation +
/// the THREE window registrations (ONE OnKey identity for keydown
/// AND keyup — the blur lambda is a DIFFERENT object). The
/// get_modifier_state seam rides NO leg (the value-resolution
/// convention — the «Accel» literal lives IN the port).
pub(in crate::host::equivalence) fn wire_space_element_watch_new_tab_paste_modifier(
    spec: &TraceSpec,
) -> Verdict {
    let accel = f_bool(&spec.call, "accel");
    let existing_abort = f_opt_u64(&spec.call, "existing_abort");
    let controller = f_u64(&spec.call, "controller");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    watch_new_tab_paste_modifier(
        move |_modifier: &str| accel,
        {
            let l = legs.clone();
            move |offer: bool| {
                l.borrow_mut()
                    .push(format!("offer_new_tab_paste_and_search:{offer}"));
            }
        },
        existing_abort,
        {
            let l = legs.clone();
            let c = controller;
            move || {
                l.borrow_mut().push(format!("new_abort_controller:{c}"));
                c
            }
        },
        {
            let l = legs.clone();
            move |ctrl: u64, event: &str, listener: NewTabWatchListener| {
                let name = match listener {
                    NewTabWatchListener::OnKey => "OnKey",
                    NewTabWatchListener::BlurOfferFalse => "BlurOfferFalse",
                };
                l.borrow_mut()
                    .push(format!("add_window_listener:{ctrl}:{event}:{name}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2557 onKey wiring — the key-handler lambda of the watch;
/// the «Accel» literal rides IN the port; the modifier state passes
/// through to the offer seam (the leg carries the state).
pub(in crate::host::equivalence) fn wire_space_element_on_key(spec: &TraceSpec) -> Verdict {
    let accel = f_bool(&spec.call, "accel");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    on_key(move |_modifier: &str| accel, {
        let l = legs.clone();
        move |offer: bool| {
            l.borrow_mut()
                .push(format!("offer_new_tab_paste_and_search:{offer}"));
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2558 unwatchNewTabPasteModifier wiring — the OPTIONAL-CHAIN
/// abort (None skips the abort seam — the ?.-precedent); the field
/// reset is host-side (no leg); THE QUIRK: the offer(false) effect
/// fires UNCONDITIONALLY — even without an abort.
pub(in crate::host::equivalence) fn wire_space_element_unwatch_new_tab_paste_modifier(
    spec: &TraceSpec,
) -> Verdict {
    let has_abort = f_bool(&spec.call, "has_abort");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let abort: Option<Box<dyn FnOnce()>> = if has_abort {
        let l = legs.clone();
        Some(Box::new(move || {
            l.borrow_mut().push("abort_new_tab_paste".to_string());
        }))
    } else {
        None
    };
    unwatch_new_tab_paste_modifier(abort, {
        let l = legs.clone();
        move |offer: bool| {
            l.borrow_mut()
                .push(format!("offer_new_tab_paste_and_search:{offer}"));
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2559 offerNewTabPasteAndSearch wiring — the clipboard seam
/// FIRES ONLY under the ternary-true; THE QUIRK: shouldOffer =
/// !!clipboard (an EMPTY clipboard flips the offer OFF); the STRICT
/// bool guard against the attribute probe (no change -> silence);
/// the offer leg previews via the Q2560 port (the leg carries the
/// previewed string the port PASSED — the port computes it); the
/// button resolve rides NO leg.
pub(in crate::host::equivalence) fn wire_space_element_offer_new_tab_paste_and_search(
    spec: &TraceSpec,
) -> Verdict {
    let should_offer = f_bool(&spec.call, "should_offer");
    let clipboard = f_str(&spec.call, "clipboard");
    let has_attribute = f_bool(&spec.call, "has_attribute");
    let button = f_u64(&spec.call, "button");
    let sublabel = f_u64(&spec.call, "sublabel");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    offer_new_tab_paste_and_search(
        should_offer,
        {
            let l = legs.clone();
            let c = clipboard.clone();
            move || {
                l.borrow_mut().push("clipboard_for_new_tab".to_string());
                c
            }
        },
        move || button,
        {
            let l = legs.clone();
            let present = has_attribute;
            move |btn: u64, name: &str| {
                l.borrow_mut().push(format!("has_attribute:{btn}:{name}"));
                present
            }
        },
        {
            let l = legs.clone();
            let s = sublabel;
            move |btn: u64, sel: &str| {
                l.borrow_mut().push(format!("query_selector:{btn}:{sel}"));
                s
            }
        },
        {
            let l = legs.clone();
            move |sb: u64, preview: &str| {
                l.borrow_mut()
                    .push(format!("set_sublabel_value:{sb}:{preview}"));
            }
        },
        {
            let l = legs.clone();
            move |btn: u64, name: &str, value: &str| {
                l.borrow_mut()
                    .push(format!("set_attribute:{btn}:{name}:{value}"));
            }
        },
        {
            let l = legs.clone();
            move |btn: u64, name: &str| {
                l.borrow_mut()
                    .push(format!("remove_attribute:{btn}:{name}"));
            }
        },
        {
            let l = legs.clone();
            move |btn: u64, l10n: &str| {
                l.borrow_mut()
                    .push(format!("set_l10n_attributes:{btn}:{l10n}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2560 previewClipboard wiring — a PURE function: the
/// collapse + the UTF-16 cap (200 units) ride as the RESULT;
/// ZERO legs. The BMP-only fixtures (the astral/NEL classes are
/// NOT traced — the port-phase pins B127 P5f/P5k).
pub(in crate::host::equivalence) fn wire_space_element_preview_clipboard(
    spec: &TraceSpec,
) -> Verdict {
    let clipboard = f_str(&spec.call, "clipboard");
    let answer = preview_clipboard(&clipboard);
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::String(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2561 onGradientCacheChanged wiring — the workspace
/// resolves through the CHAINED get_workspace_from_id port (the
/// falsy guard returns BEFORE the gradient seam — the no-found leg
/// rides the EMPTY workspace vec); the implicit color-scheme is
/// the EMPTY string (isDarkMode IGNORED); the digest cache compares
/// STRICT === (the null field NEVER matches — the first call always
/// applies); the miss path writes the field, the color-scheme, then
/// setProperty per entry (insertion order). The digest leg carries
/// the JSON.stringify shape the port COMPUTED.
pub(in crate::host::equivalence) fn wire_space_element_on_gradient_cache_changed(
    spec: &TraceSpec,
) -> Verdict {
    let workspace_uuid = f_str(&spec.call, "workspace_uuid");
    let workspace_found = f_bool(&spec.call, "workspace_found");
    let workspace = f_u64(&spec.call, "workspace");
    let is_dark_mode = f_bool(&spec.call, "is_dark_mode");
    let is_explicit_mode = f_bool(&spec.call, "is_explicit_mode");
    let palette: Vec<(String, String)> = match spec.call.get("palette") {
        None => Vec::new(),
        Some(v) => serde_json::from_value(v.clone())
            .unwrap_or_else(|_| panic!("the trace carries the palette entries array")),
    };
    let applied_palette: Option<String> = match spec.call.get("applied_palette") {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_str()
                .unwrap_or_else(|| panic!("the trace carries the optional string applied_palette"))
                .to_string(),
        ),
    };
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    on_gradient_cache_changed(
        &workspace_uuid,
        {
            let uuid = workspace_uuid.clone();
            let found = workspace_found;
            move || {
                if found {
                    Ok(vec![Workspace {
                        uuid,
                        container_tab_id: 0,
                    }])
                } else {
                    Ok(vec![])
                }
            }
        },
        {
            let l = legs.clone();
            let w = workspace;
            let dark = is_dark_mode;
            let explicit = is_explicit_mode;
            let entries = palette.clone();
            move |_ws: &Workspace| {
                l.borrow_mut()
                    .push(format!("get_gradient_for_workspace:{w}"));
                ThemeGradient {
                    is_dark_mode: dark,
                    is_explicit_mode: explicit,
                    palette_styles: entries,
                }
            }
        },
        applied_palette.as_deref(),
        {
            let l = legs.clone();
            move |digest: &str| {
                l.borrow_mut().push(format!("set_applied_palette:{digest}"));
            }
        },
        {
            let l = legs.clone();
            move |scheme: &str| {
                l.borrow_mut().push(format!("set_color_scheme:{scheme}"));
            }
        },
        {
            let l = legs.clone();
            move |prop: &str, value: &str| {
                l.borrow_mut().push(format!("set_property:{prop}:{value}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2563 clearThemeStyles wiring — the FIXED sequence (no
/// branches): the shared field reset, the EMPTY color-scheme write
/// (the trailing-colon leg), the TWO removeProperty literals (the
/// dynamic palette entries are NOT removed — the original's own
/// asymmetry).
pub(in crate::host::equivalence) fn wire_space_element_clear_theme_styles(
    spec: &TraceSpec,
) -> Verdict {
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    clear_theme_styles(
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("reset_applied_palette".to_string());
            }
        },
        {
            let l = legs.clone();
            move |scheme: &str| {
                l.borrow_mut().push(format!("set_color_scheme:{scheme}"));
            }
        },
        {
            let l = legs.clone();
            move |prop: &str| {
                l.borrow_mut().push(format!("remove_property:{prop}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2564 openMoveTabsToWorkspacePanel wiring — the closest
/// REBINDING first (every LATER effect uses the closest'ed
/// toolbarbutton; the closest-null guard: the call FIRES before
/// the guard); the FIXED sequence (getElementById -> innerHTML ""
/// -> getWorkspaces(true) -> per-workspace menu items with the
/// CONSTRUCTED command handlers -> setAttribute open/true -> the
/// CONSTRUCTED popuphidden handler ({ once: true }) -> openPopup
/// with the VERBATIM anchor/offsets). The constructed-handler
/// boxes ride AFTER the port returns (the drive fact — the b121
/// setup_scroll precedent): "command" fires the captured handlers
/// in registration order, "popuphidden" fires the remove leg.
pub(in crate::host::equivalence) fn wire_space_element_open_move_tabs_to_workspace_panel(
    spec: &TraceSpec,
) -> Verdict {
    let drive = f_str(&spec.call, "drive");
    let button = f_u64(&spec.call, "button");
    let closest_result = f_opt_u64(&spec.call, "closest_result");
    let popup = f_u64(&spec.call, "popup");
    let workspaces: Vec<(u64, u64)> = match spec.call.get("workspaces") {
        None => Vec::new(),
        Some(v) => serde_json::from_value(v.clone())
            .unwrap_or_else(|_| panic!("the trace carries the workspaces pairs array")),
    };
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    // the DEDICATED Arc collector for the command-run legs (the
    // Arc seam cannot carry the Rc legs — the closure must be
    // Send+Sync, clippy::arc_with_non_send_sync; the house style
    // is the structural fix, NOT an allow — the b121 lesson)
    let run_legs: std::sync::Arc<std::sync::Mutex<Vec<String>>> =
        std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let mut captured_commands: Vec<Box<dyn Fn() + 'static>> = Vec::new();
    let mut captured_popuphidden: Option<Box<dyn Fn() + 'static>> = None;
    // the workspace -> menu-item map (the generate_menu_item seam
    // returns the item handle the trace pins per workspace)
    let item_of: HashMap<u64, u64> = workspaces.iter().cloned().collect();
    open_move_tabs_to_workspace_panel(
        button,
        {
            let l = legs.clone();
            let found = closest_result;
            move |btn: u64, name: &str| {
                l.borrow_mut()
                    .push(format!("closest_toolbarbutton:{btn}:{name}"));
                found
            }
        },
        {
            let l = legs.clone();
            let p = popup;
            move |id: &str| {
                l.borrow_mut().push(format!("get_element_by_id:{id}"));
                p
            }
        },
        {
            let l = legs.clone();
            move |p: u64, html: String| {
                l.borrow_mut().push(format!("set_inner_html:{p}:{html}"));
            }
        },
        {
            let l = legs.clone();
            let pairs = workspaces.clone();
            move |strict: bool| {
                l.borrow_mut().push(format!("get_workspaces:{strict}"));
                pairs.iter().map(|(ws, _)| *ws).collect()
            }
        },
        {
            let l = legs.clone();
            let items = item_of.clone();
            move |ws: u64| {
                l.borrow_mut().push(format!("generate_menu_item:{ws}"));
                items[&ws]
            }
        },
        {
            let l = legs.clone();
            let c = &mut captured_commands;
            move |item: u64, event: &str, handler: Box<dyn Fn() + 'static>| {
                l.borrow_mut()
                    .push(format!("add_item_command_listener:{item}:{event}"));
                c.push(handler);
            }
        },
        {
            let l = legs.clone();
            move |p: u64, item: u64| {
                l.borrow_mut().push(format!("append_child:{p}:{item}"));
            }
        },
        {
            let l = legs.clone();
            move |btn: u64, name: &str, value: String| {
                l.borrow_mut()
                    .push(format!("set_attribute:{btn}:{name}:{value}"));
            }
        },
        {
            let l = legs.clone();
            let c = &mut captured_popuphidden;
            move |p: u64, event: &str, handler: Box<dyn Fn() + 'static>, once: bool| {
                l.borrow_mut()
                    .push(format!("add_popup_listener:{p}:{event}:{once}"));
                *c = Some(handler);
            }
        },
        {
            let l = legs.clone();
            move |btn: u64, name: &str| {
                l.borrow_mut()
                    .push(format!("remove_attribute:{btn}:{name}"));
            }
        },
        {
            let l = legs.clone();
            move |p: u64, btn: u64, anchor: &str, x: i32, y: i32, ctx: bool| {
                l.borrow_mut()
                    .push(format!("open_popup:{p}:{btn}:{anchor}:{x}:{y}:{ctx}"));
            }
        },
        {
            let rl = run_legs.clone();
            std::sync::Arc::new(move |ws: u64| {
                rl.lock()
                    .expect("the run-legs lock is not poisoned")
                    .push(format!("run_move_command:{ws}"));
            }) as std::sync::Arc<dyn Fn(u64) + 'static>
        },
    );
    // the CONSTRUCTED-handler drive (AFTER the registration sequence)
    if drive == "command" {
        for handler in captured_commands.drain(..) {
            handler();
        }
    } else if drive == "popuphidden" {
        if let Some(handler) = captured_popuphidden.take() {
            handler();
        }
    }
    // the merge: the registration legs FIRST, the command-run legs
    // LAST (the run legs fire ONLY during the drive — the order
    // the trace pins)
    let mut observed = legs.borrow().clone();
    let run_observed = run_legs
        .lock()
        .expect("the run-legs lock is not poisoned")
        .clone();
    observed.extend(run_observed);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
