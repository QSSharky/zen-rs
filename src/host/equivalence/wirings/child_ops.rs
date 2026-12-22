// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The ZEN-BOOSTS-CHILD family wirings — INTEGRATION-115 (the
//! ZenBoosts cluster slice 4: the ZenBoostsChild actor family — the
//! 24 Rust ports of `zen::boosts::child_ops`; 106 trace cells).
//!
//! The leg conventions (the b102-b115 house style — colon-joined,
//! flattened; EVERY seam call rides a leg — the boolean-gate seams
//! TOO): the EXTERNAL actor API (send_async_message / send_query —
//! the payloads flatten: the NotifyPayload {topic}:{msg|«null»}; the
//! ZapBarUpdatePayload entries:{N} — the ZapBarEntry OPAQUE marker
//! rides the COUNT; the ZapBarStatePayload {visible}; the generic D
//! rides the COMPACT JSON with SORTED keys — the serde_json BTreeMap
//! order); the DOCUMENT seams (add/remove_event_listener:{event}
//! :{capture}; query_selector_match:{sel}); the SIBLING dispatch
//! seams (the B255 BARE convention — the composed seams carry NO
//! internal legs; the seam ARGS ride): disable_zap_mode /
//! remove_event_listeners / add_event_listeners /
//! clear_zap_selectors:{list} / start_zapping_overlay:{mode|«null»} /
//! matching_focus_selectors (the no-arg toggle call BARE; the
//! has_zap_entries call carries the facts flatten) /
//! send_notify:{topic}[:{msg}] / send_to_zap_bar:{name}:{payload} /
//! preview_zap:{sel} / end_zap_preview / unzap:{sel} /
//! handle_event:{event_type}:{preventable}; the HOST construction
//! dispatches (construct_zap_overlay:{mode} /
//! construct_selector_component / tear_down — the lazy.* new + the
//! initialize + the overlay?.tearDown optional-chain).
//!
//! The B251 WRITTEN-state convention (the share_dialog
//! signature_mouse_up precedent): the temp_show / temp_hide ports
//! mutate the &mut Vec state carrier — the wire renders the POST-
//! state as the zapped_elements_temp_shown:{COUNT} leg (the list
//! rides the COUNT — the points:{N} precedent; the contents ride the
//! initial facts + the sweep snapshot leg).
//!
//! The sweep HELPERS (sweep_set_unhide_attribute /
//! sweep_remove_unhide_attributes / sweep_remove_unhide_per_selector
//! — the Q0682/Q0684/Q0685 SKIP-registered rows) ride as OPAQUE
//! dispatch seams inside the DONE temp_show / temp_hide ports —
//! their internal query/set legs stay HOST-SIDE; they carry NO wire
//! of their own (NOT_STARTED rows, layer 5, UNTOUCHED).
//!
//! The queue layer-5 NOT_STARTED positions stay UNTOUCHED: Q0666
//! receiveMessage / Q0674 filter (canonical-name-collision) + the
//! forEach lines Q0682 / Q0684 / Q0685 (the B303 attribution).
//!
//! The NON-TRACE classes (the TWO — the docs-only, recorded NOT
//! fixed; the json_f64 / B241 precedents): (1) the has_zap_entries
//! zapSelectors-MISSING TypeError (the JS selectors?.zapSelectors
//! .length THROWS on a non-null selectors lacking the field — the
//! B406 H8 pin; the port carrier-doc :962-980 — the throw is
//! HOST-side, NOT mirrored; the host supplies well-formed facts);
//! (2) the send_to_zap_bar try-CATCH drop (the destroyed-actor
//! silence — the ORIGINAL :415-421 catch {} — the B300 U3a-U3d pin;
//! the Rust seams are TOTAL, the drop path is HOST-side; the trace
//! format carries no exception).

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::boosts::child_ops::{
    add_event_listeners, add_zap_selector, clear_zap_selectors, did_destroy, disable_picker_mode,
    disable_zap_mode, get_zap_selectors, handle_zap_bar_message, handle_zap_event, has_zap_entries,
    host_without_port, is_zap_mode_enabled, matching_focus_selectors, on_picker_selection,
    remove_event_listeners, remove_zap_selector, send_notify, send_to_zap_bar, send_zap_bar_update,
    start_picking_overlay, start_zapping_overlay, temp_hide_zapped_element,
    temp_show_zapped_element, toggle_zap_mode, NotifyPayload, ZapBarEntry, ZapBarStatePayload,
    ZapBarUpdatePayload, ZapEvent, ZapSelectorAddPayload, ZapSelectorClearPayload,
    ZapSelectorRemovePayload, ZapSelectorsFacts,
};
use serde_json::Value;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

// ================================================================
// the fact-read helpers (the call-riding fact convention — the
// facts:{} stays EMPTY; EVERY fact rides the call free-JSON)
// ================================================================

fn f_str(call: &Value, key: &str) -> String {
    call[key]
        .as_str()
        .unwrap_or_else(|| panic!("the trace carries the string fact {key}"))
        .to_string()
}

/// The Option<string> read (null OR absent → None).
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

fn f_str_array(call: &Value, key: &str) -> Vec<String> {
    serde_json::from_value(call[key].clone())
        .unwrap_or_else(|_| panic!("the trace carries the string array {key}"))
}

/// The Option<string-array> read (null OR absent → None).
fn f_opt_str_array(call: &Value, key: &str) -> Option<Vec<String>> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            serde_json::from_value(v.clone())
                .unwrap_or_else(|_| panic!("the trace carries the optional string array {key}")),
        ),
    }
}

/// The string-keyed fact map (absent key → the EMPTY map — the
/// mirror default model).
fn map_of<T: serde::de::DeserializeOwned>(call: &Value, key: &str) -> HashMap<String, T> {
    match call.get(key) {
        None => HashMap::new(),
        Some(v) => serde_json::from_value(v.clone())
            .unwrap_or_else(|_| panic!("the trace carries the fact map {key}")),
    }
}

/// The Option<&str> leg form (None → «null»).
fn fmt_opt(s: Option<&str>) -> String {
    s.unwrap_or("null").to_string()
}

/// The comma-joined list leg form (empty → «»).
fn join_list(list: &[&str]) -> String {
    list.join(",")
}

// ================================================================
// the wire functions (the 24 ports — the trace-family order)
// ================================================================

/// The Q0690 sendNotify wiring — the single send_async_message leg
/// (the fixed «ZenBoost:Notify» name; the {topic, msg} payload; the
/// msg default null).
pub(in crate::host::equivalence) fn wire_child_ops_send_notify(spec: &TraceSpec) -> Verdict {
    let topic = f_str(&spec.call, "topic");
    let msg = f_opt_str(&spec.call, "msg");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    send_notify(&topic, msg.as_deref(), {
        let l = legs.clone();
        move |name: &str, payload: NotifyPayload| {
            l.borrow_mut().push(format!(
                "send_async_message:{}:{}:{}",
                name,
                payload.topic,
                fmt_opt(payload.msg)
            ));
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0677 onPickerSelection wiring — the send_notify sibling
/// dispatch (the fixed «selector-picker-picked» topic; the selector
/// rides as the msg).
pub(in crate::host::equivalence) fn wire_child_ops_on_picker_selection(
    spec: &TraceSpec,
) -> Verdict {
    let css_selector = f_str(&spec.call, "css_selector");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    on_picker_selection(&css_selector, {
        let l = legs.clone();
        move |topic: &str, msg: Option<&str>| {
            l.borrow_mut()
                .push(format!("send_notify:{}:{}", topic, fmt_opt(msg)));
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0687 sendZapBarUpdate wiring — the send_to_zap_bar sibling
/// dispatch (the «ZenBoost:ZapBarUpdate» name; the entries OPAQUE —
/// the COUNT rides; the ZapBarEntry unit carrier built from the
/// trace count).
pub(in crate::host::equivalence) fn wire_child_ops_send_zap_bar_update(
    spec: &TraceSpec,
) -> Verdict {
    let n = f_u64(&spec.call, "entries_count") as usize;
    let entries: Vec<ZapBarEntry> = vec![ZapBarEntry; n];
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    send_zap_bar_update(&entries, {
        let l = legs.clone();
        move |name: &str, payload: ZapBarUpdatePayload| {
            l.borrow_mut().push(format!(
                "send_to_zap_bar:{}:entries:{}",
                name,
                payload.entries.len()
            ));
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0678 addZapSelector wiring — the send_query leg (the
/// {action:«add», selector, domain, mode} payload; the mode default
/// «zap»; the domain rides RAW — no falsy guard).
pub(in crate::host::equivalence) fn wire_child_ops_add_zap_selector(spec: &TraceSpec) -> Verdict {
    let selector = f_str(&spec.call, "selector");
    let domain = f_opt_str(&spec.call, "domain");
    let mode = f_opt_str(&spec.call, "mode");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    add_zap_selector(&selector, domain.as_deref(), mode.as_deref(), {
        let l = legs.clone();
        move |name: &str, payload: ZapSelectorAddPayload| {
            l.borrow_mut().push(format!(
                "send_query:{}:{}:{}:{}:{}",
                name,
                payload.action,
                payload.selector,
                fmt_opt(payload.domain),
                payload.mode
            ));
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0668 hostWithoutPort wiring — the PURE port-less host (the
/// host?.split(":")[0]; the None leg; the no-colon leg rides the
/// whole; the leading-colon leg is the empty before).
pub(in crate::host::equivalence) fn wire_child_ops_host_without_port(spec: &TraceSpec) -> Verdict {
    let host = f_opt_str(&spec.call, "host");
    let result = host_without_port(host.as_deref());
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            result.map_or(Value::Null, |s| Value::String(s.to_string())),
        ),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q0671 isZapModeEnabled wiring — the PURE state-and-mode
/// check (the && SHORT-CIRCUIT; the !mode FALSY mirror; the ===
/// CASE-SENSITIVE).
pub(in crate::host::equivalence) fn wire_child_ops_is_zap_mode_enabled(
    spec: &TraceSpec,
) -> Verdict {
    let current_state = f_str(&spec.call, "current_state");
    let zap_mode = f_str(&spec.call, "zap_mode");
    let mode = f_opt_str(&spec.call, "mode");
    let result = is_zap_mode_enabled(&current_state, &zap_mode, mode.as_deref());
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(result)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q0663 handleZapEvent wiring — the event dispatcher (the
/// ALL_EVENTS_SET union gate -> the overlay handleEvent with the
/// PREVENTABLE flag; the event_type rides as the observable proxy
/// for the OPAQUE event marker).
pub(in crate::host::equivalence) fn wire_child_ops_handle_zap_event(spec: &TraceSpec) -> Verdict {
    let event_type = f_str(&spec.call, "event_type");
    let event = ZapEvent;
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    handle_zap_event(&event, &event_type, {
        let l = legs.clone();
        let et = event_type.clone();
        move |_, preventable: bool| {
            l.borrow_mut()
                .push(format!("handle_event:{}:{}", et, preventable));
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0688 sendToZapBar wiring — the generic zap-bar sender (the
/// name + data ride VERBATIM; the data flattens to the COMPACT JSON
/// with SORTED keys — the serde_json BTreeMap order; the try-CATCH
/// destroyed-actor drop is HOST-side — untraceable class).
pub(in crate::host::equivalence) fn wire_child_ops_send_to_zap_bar(spec: &TraceSpec) -> Verdict {
    let name = f_str(&spec.call, "name");
    let data: Value = spec.call["data"].clone();
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    send_to_zap_bar(&name, data, {
        let l = legs.clone();
        move |n: &str, d: Value| {
            l.borrow_mut()
                .push(format!("send_async_message:{}:{}", n, d));
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0679 clearZapSelectors wiring — the wildcard
/// selector-clear (the {action:«clear», selector:«*», domain, mode,
/// selectors} payload; the selectors default null — [] DISTINCT;
/// the mode REQUIRED; the domain rides RAW).
pub(in crate::host::equivalence) fn wire_child_ops_clear_zap_selectors(
    spec: &TraceSpec,
) -> Verdict {
    let mode = f_str(&spec.call, "mode");
    let domain = f_opt_str(&spec.call, "domain");
    let selectors_owned = f_opt_str_array(&spec.call, "selectors");
    let selectors_refs: Option<Vec<&str>> = selectors_owned
        .as_ref()
        .map(|v| v.iter().map(|s| s.as_str()).collect());
    let selectors_slice: Option<&[&str]> = selectors_refs.as_deref();
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    clear_zap_selectors(&mode, selectors_slice, domain.as_deref(), {
        let l = legs.clone();
        move |name: &str, payload: ZapSelectorClearPayload| {
            let sel = match payload.selectors {
                None => "null".to_string(),
                Some(list) => join_list(list),
            };
            l.borrow_mut().push(format!(
                "send_query:{}:{}:{}:{}:{}:{}",
                name,
                payload.action,
                payload.selector,
                fmt_opt(payload.domain),
                payload.mode,
                sel
            ));
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0680 removeZapSelector wiring — the single-selector remove
/// (the {action:«remove», selector, domain, mode} payload; the mode
/// default «zap»; the selector + domain ride RAW).
pub(in crate::host::equivalence) fn wire_child_ops_remove_zap_selector(
    spec: &TraceSpec,
) -> Verdict {
    let selector = f_str(&spec.call, "selector");
    let domain = f_opt_str(&spec.call, "domain");
    let mode = f_opt_str(&spec.call, "mode");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    remove_zap_selector(&selector, domain.as_deref(), mode.as_deref(), {
        let l = legs.clone();
        move |name: &str, payload: ZapSelectorRemovePayload| {
            l.borrow_mut().push(format!(
                "send_query:{}:{}:{}:{}:{}",
                name,
                payload.action,
                payload.selector,
                fmt_opt(payload.domain),
                payload.mode
            ));
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0669 getZapSelectors wiring — the selectors fetch (the
/// !domain FALSY guard -> null with ZERO query legs; the valid path
/// returns the sendQuery handle).
pub(in crate::host::equivalence) fn wire_child_ops_get_zap_selectors(spec: &TraceSpec) -> Verdict {
    let domain = f_opt_str(&spec.call, "domain");
    let handle = f_u64(&spec.call, "handle");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let result = get_zap_selectors(domain.as_deref(), {
        let l = legs.clone();
        move |name: &str, dom: &str| -> u64 {
            l.borrow_mut().push(format!("send_query:{}:{}", name, dom));
            handle
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            result.map_or(Value::Null, Value::from),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0662 didDestroy wiring — the actor-destruction handler (the
/// disable fires ONLY on the strict === ZAP match; the removal is
/// UNCONDITIONAL; both are sibling dispatch seams).
pub(in crate::host::equivalence) fn wire_child_ops_did_destroy(spec: &TraceSpec) -> Verdict {
    let current_state = f_str(&spec.call, "current_state");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    did_destroy(
        &current_state,
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("disable_zap_mode".to_string());
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("remove_event_listeners".to_string());
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0664 addEventListeners wiring — the listener installer (the
/// FULL 28-leg sweep — both loops UNCONDITIONAL; the capture ALWAYS
/// true; the written-state true return).
pub(in crate::host::equivalence) fn wire_child_ops_add_event_listeners(
    spec: &TraceSpec,
) -> Verdict {
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let result = add_event_listeners({
        let l = legs.clone();
        move |event: &str, capture: bool| {
            l.borrow_mut()
                .push(format!("add_event_listener:{}:{}", event, capture));
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0665 removeEventListeners wiring — the listener remover (the
/// flag gates ONLY the second loop — the overlay loop always runs;
/// the written-state false return — INDEPENDENT of the input flag).
pub(in crate::host::equivalence) fn wire_child_ops_remove_event_listeners(
    spec: &TraceSpec,
) -> Verdict {
    let flag = f_bool(&spec.call, "preventable_events_added");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let result = remove_event_listeners(flag, {
        let l = legs.clone();
        move |event: &str, capture: bool| {
            l.borrow_mut()
                .push(format!("remove_event_listener:{}:{}", event, capture));
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0686 disableZapMode wiring — the zap-mode shutdown (the
/// NONE-guard; the optional-chain tear-down; the zap-bar hidden
/// message + the notify; the written-state Some(«none»)).
pub(in crate::host::equivalence) fn wire_child_ops_disable_zap_mode(spec: &TraceSpec) -> Verdict {
    let current_state = f_str(&spec.call, "current_state");
    let overlay_present = f_bool(&spec.call, "overlay_present");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let tear_down = if overlay_present {
        let l = legs.clone();
        Some(move || {
            l.borrow_mut().push("tear_down".to_string());
        })
    } else {
        None
    };
    let result = disable_zap_mode(
        &current_state,
        tear_down,
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("remove_event_listeners".to_string());
            }
        },
        {
            let l = legs.clone();
            move |name: &str, payload: ZapBarStatePayload| {
                l.borrow_mut()
                    .push(format!("send_to_zap_bar:{}:{}", name, payload.visible));
            }
        },
        {
            let l = legs.clone();
            move |topic: &str, msg: Option<&str>| {
                l.borrow_mut()
                    .push(format!("send_notify:{}:{}", topic, fmt_opt(msg)));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            result.map_or(Value::Null, |s| Value::String(s.to_string())),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0689 disablePickerMode wiring — the picker-mode shutdown
/// (the SAME NONE-guard shape MINUS the zap-bar message; the
/// «ondisable» msg; ANY other state takes the FULL path).
pub(in crate::host::equivalence) fn wire_child_ops_disable_picker_mode(
    spec: &TraceSpec,
) -> Verdict {
    let current_state = f_str(&spec.call, "current_state");
    let overlay_present = f_bool(&spec.call, "overlay_present");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let tear_down = if overlay_present {
        let l = legs.clone();
        Some(move || {
            l.borrow_mut().push("tear_down".to_string());
        })
    } else {
        None
    };
    let result = disable_picker_mode(
        &current_state,
        tear_down,
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("remove_event_listeners".to_string());
            }
        },
        {
            let l = legs.clone();
            move |topic: &str, msg: Option<&str>| {
                l.borrow_mut()
                    .push(format!("send_notify:{}:{}", topic, fmt_opt(msg)));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            result.map_or(Value::Null, |s| Value::String(s.to_string())),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0667 handleZapBarMessage wiring — the chrome zap-bar router
/// (the DOUBLE guard state!==ZAP || !overlay; the switch over the
/// three names — NO default).
pub(in crate::host::equivalence) fn wire_child_ops_handle_zap_bar_message(
    spec: &TraceSpec,
) -> Verdict {
    let current_state = f_str(&spec.call, "current_state");
    let overlay_present = f_bool(&spec.call, "overlay_present");
    let message_name = f_str(&spec.call, "message_name");
    let selector = f_str(&spec.call, "selector");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    handle_zap_bar_message(
        &current_state,
        overlay_present,
        &message_name,
        &selector,
        {
            let l = legs.clone();
            move |sel: &str| {
                l.borrow_mut().push(format!("preview_zap:{}", sel));
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("end_zap_preview".to_string());
            }
        },
        {
            let l = legs.clone();
            move |sel: &str| {
                l.borrow_mut().push(format!("unzap:{}", sel));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0670 toggleZapMode wiring — the zap-mode toggle state
/// machine (the sameMode compare BEFORE the disable; the PICKER
/// early exit; the focus clear-path; the overlay start). The
/// matching_focus_selectors seam is the NO-ARG toggle call (BARE
/// leg); the answer rides the focus_matching fact.
pub(in crate::host::equivalence) fn wire_child_ops_toggle_zap_mode(spec: &TraceSpec) -> Verdict {
    let mode = f_opt_str(&spec.call, "mode");
    let current_state = f_str(&spec.call, "current_state");
    let zap_mode = f_str(&spec.call, "zap_mode");
    let focus_matching = f_str_array(&spec.call, "focus_matching");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    toggle_zap_mode(
        mode.as_deref(),
        &current_state,
        &zap_mode,
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("disable_zap_mode".to_string());
            }
        },
        {
            let l = legs.clone();
            let fm = focus_matching.clone();
            move || -> Vec<String> {
                l.borrow_mut().push("matching_focus_selectors".to_string());
                fm
            }
        },
        {
            let l = legs.clone();
            move |list: Vec<String>| {
                l.borrow_mut()
                    .push(format!("clear_zap_selectors:{}", list.join(",")));
            }
        },
        {
            let l = legs.clone();
            move |topic: &str| {
                l.borrow_mut().push(format!("send_notify:{}", topic));
            }
        },
        {
            let l = legs.clone();
            move |m: Option<&str>| {
                l.borrow_mut()
                    .push(format!("start_zapping_overlay:{}", fmt_opt(m)));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0672 hasZapEntries wiring — the entries presence check (the
/// mode GATE selects the leg; the null selectors ride through to the
/// seam; the matching_focus_selectors seam carries the FACTS
/// flatten — the zap_selectors list; the zapSelectors-missing
/// TypeError is HOST-side — untraceable class).
pub(in crate::host::equivalence) fn wire_child_ops_has_zap_entries(spec: &TraceSpec) -> Verdict {
    let mode = f_opt_str(&spec.call, "mode");
    let focus_matching = f_str_array(&spec.call, "focus_matching");
    // The ZapSelectorsFacts carrier — the single observed field
    // (zap_selectors); the missing-field throw is HOST-side
    // (untraceable class 1), so the wire reads a well-formed array
    // (absent field -> the EMPTY list — the host-supplied domain).
    let zap_owned: Option<Vec<String>> = match spec.call.get("selectors") {
        None | Some(Value::Null) => None,
        Some(v) => match v.get("zap_selectors") {
            None => Some(Vec::new()),
            Some(arr) => serde_json::from_value(arr.clone())
                .unwrap_or_else(|_| panic!("the trace carries the zap_selectors array")),
        },
    };
    let zap_refs: Option<Vec<&str>> = zap_owned
        .as_ref()
        .map(|v| v.iter().map(|s| s.as_str()).collect());
    let facts: Option<ZapSelectorsFacts> = zap_refs.as_ref().map(|refs| ZapSelectorsFacts {
        zap_selectors: refs.as_slice(),
    });
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let result = has_zap_entries(mode.as_deref(), facts.as_ref(), {
        let l = legs.clone();
        let fm = focus_matching.clone();
        move |sel: Option<&ZapSelectorsFacts>| -> Vec<String> {
            let facts_leg = match sel {
                None => "null".to_string(),
                Some(f) => join_list(f.zap_selectors),
            };
            l.borrow_mut()
                .push(format!("matching_focus_selectors:{}", facts_leg));
            fm
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0673 matchingFocusSelectors wiring — the focus selector
/// matcher (the ?? [] collapse; the per-selector query match seam;
/// the throw convergence is HOST-side — the seam is TOTAL).
pub(in crate::host::equivalence) fn wire_child_ops_matching_focus_selectors(
    spec: &TraceSpec,
) -> Verdict {
    let focus_owned = f_opt_str_array(&spec.call, "focus_selectors");
    let focus_refs: Option<Vec<&str>> = focus_owned
        .as_ref()
        .map(|v| v.iter().map(|s| s.as_str()).collect());
    let focus_slice: Option<&[&str]> = focus_refs.as_deref();
    let match_answers = map_of::<bool>(&spec.call, "match_answers");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let result = matching_focus_selectors(focus_slice, {
        let l = legs.clone();
        move |sel: &str| -> bool {
            l.borrow_mut().push(format!("query_selector_match:{}", sel));
            match_answers.get(sel).copied().unwrap_or(false)
        }
    });
    let observed = legs.borrow().clone();
    let result_value = Value::Array(result.iter().map(|s| Value::String(s.clone())).collect());
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result_value),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0675 startZappingOverlay wiring — the zap-overlay starter
/// (the ZAP guard; the mode default «zap» RESOLVES BEFORE the gate;
/// the zap-bar leg fires ONLY on the zap mode; Some(«zap»)).
pub(in crate::host::equivalence) fn wire_child_ops_start_zapping_overlay(
    spec: &TraceSpec,
) -> Verdict {
    let current_state = f_str(&spec.call, "current_state");
    let mode = f_opt_str(&spec.call, "mode");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let result = start_zapping_overlay(
        &current_state,
        mode.as_deref(),
        {
            let l = legs.clone();
            move |name: &str, payload: ZapBarStatePayload| {
                l.borrow_mut()
                    .push(format!("send_to_zap_bar:{}:{}", name, payload.visible));
            }
        },
        {
            let l = legs.clone();
            move |m: &str| {
                l.borrow_mut().push(format!("construct_zap_overlay:{}", m));
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("add_event_listeners".to_string());
            }
        },
        {
            let l = legs.clone();
            move |topic: &str| {
                l.borrow_mut().push(format!("send_notify:{}", topic));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            result.map_or(Value::Null, |s| Value::String(s.to_string())),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0676 startPickingOverlay wiring — the selector-picker
/// starter (the PICKER guard; the «onenable» notify; the component
/// ids [] + the bound callback are HOST-side; Some(«picker»)).
pub(in crate::host::equivalence) fn wire_child_ops_start_picking_overlay(
    spec: &TraceSpec,
) -> Verdict {
    let current_state = f_str(&spec.call, "current_state");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let result = start_picking_overlay(
        &current_state,
        {
            let l = legs.clone();
            move || {
                l.borrow_mut()
                    .push("construct_selector_component".to_string());
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("add_event_listeners".to_string());
            }
        },
        {
            let l = legs.clone();
            move |topic: &str, msg: Option<&str>| {
                l.borrow_mut()
                    .push(format!("send_notify:{}:{}", topic, fmt_opt(msg)));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(
            &spec.expected.result,
            result.map_or(Value::Null, |s| Value::String(s.to_string())),
        ),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0681 tempShowZappedElement wiring — the temporary reveal
/// (the UNGATED sweep dispatch — the OPAQUE sibling, its query/set
/// legs HOST-side; the dedup push; the POST-state COUNT leg — the
/// B251 written-state convention).
pub(in crate::host::equivalence) fn wire_child_ops_temp_show_zapped_element(
    spec: &TraceSpec,
) -> Verdict {
    let selector = f_str(&spec.call, "selector");
    let mut temp_shown: Vec<String> = f_str_array(&spec.call, "temp_shown");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    temp_show_zapped_element(&selector, &mut temp_shown, {
        let l = legs.clone();
        move |sel: &str| {
            l.borrow_mut()
                .push(format!("sweep_set_unhide_attribute:{}", sel));
        }
    });
    legs.borrow_mut()
        .push(format!("zapped_elements_temp_shown:{}", temp_shown.len()));
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0683 tempHideZappedElement wiring — the temporary hide (the
/// nested sweep dispatch over the FULL snapshot — the OPAQUE sibling;
/// the UNCONDITIONAL reset; the POST-state COUNT 0).
pub(in crate::host::equivalence) fn wire_child_ops_temp_hide_zapped_element(
    spec: &TraceSpec,
) -> Verdict {
    let mut temp_shown: Vec<String> = f_str_array(&spec.call, "temp_shown");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    temp_hide_zapped_element(&mut temp_shown, {
        let l = legs.clone();
        move |list: &[&str]| {
            l.borrow_mut().push(format!(
                "sweep_remove_unhide_attributes:{}",
                join_list(list)
            ));
        }
    });
    legs.borrow_mut()
        .push(format!("zapped_elements_temp_shown:{}", temp_shown.len()));
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
