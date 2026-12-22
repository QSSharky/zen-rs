// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The WINDOW-SYNC family wirings — INTEGRATION-118 (the
//! ZenWindowSync family, slice 1 — the sync INFRASTRUCTURE: the
//! SIXTEEN DONE ports of `zen::sessionstore::zen_window_sync`; 47
//! trace cells).
//!
//! The leg conventions (the b102-b118 house style — colon-joined,
//! flattened; EVERY seam call rides a leg): the window-iteration
//! filter legs is_closing:{win} / callback:{win} — the IDENTITY leg
//! (window === aWindow) SHORT-CIRCUITS the closing read (the aWindow
//! entry NEVER rides an is_closing leg — the Q2104/Q2105 pins); the
//! handler-set legs has:{h} / add:{h} / delete:{h} — the addSyncHandler
//! || SHORT-CIRCUIT pins: a falsy handler NEVER reaches has; the
//! dispatch core legs handler_exists:{on_type} / dispatch:{on_type} —
//! the CONSTRUCTED name on BOTH seams (canon #32 — the port owns the
//! `on_{type}` template); the DOM legs get_element_by_id:{win}:{id} /
//! has_attribute:{it}:{name} / get_attribute:{it}:{name} /
//! set_attribute:{it}:{name}:{value} / remove_attribute:{it}:{name} /
//! query_selector:{it}:{selector} / set_l10n_args:{win}:{target}:{value}
//! — the two-argument FFI shape (the parent_ops remove_observer
//! precedent); the observer legs add_observer:{topic} /
//! remove_observer:{topic} — the OBSERVING topics ride VERBATIM in
//! order; the swap-queue legs queue_then / queue_catch:{swap} /
//! set_queue:{q} and the in-flight legs add_inflight:{tab} / callback /
//! delete_inflight:{tab} — the ORDER pins the queue/finally shape.
//!
//! The Result<R, String> encoding (Q2110) — FIXED by the b118 probe
//! witness: Ok(dispatch) rides the value AS-IS; Err rides the VERBATIM
//! «No handler for event type: ...» message as the result string (the
//! throw model; NO pre-existing wire precedent for a PORT-level
//! Result — the share_dialog Results ride the SEAM side only; the
//! Q1121 canon #32 precedent covers the MESSAGE, not the encoding).
//!
//! The f64 discipline: this slice carries NO f64 operand (the ports
//! are u64 handles + strings + bools) — no MARKER decode needed.
//!
//! The leading-# convention (B171): #browserWindowsList /
//! #runOnAllWindows / #runOnAllWindowsAsync / #newTabSyncId /
//! #syncTabSubtitle / #maybeSyncAttributeChange / #enqueueSwap /
//! #withTabSwapInFlight / #handleNextEventInternal -> the bare port
//! names.
//!
//! The queue layer-5 NOT_STARTED positions stay UNTOUCHED (the 38
//! NOT_STARTED rows of the ZenWindowSync.sys.mjs family — the
//! init-side / teardown / DOM-handler class; slice 2 = b119).

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::sessionstore::zen_window_sync::{
    add_sync_handler, browser_windows_list, enqueue_swap, first_synced_window,
    get_item_from_window, handle_next_event_internal, init, log, maybe_sync_attribute_change,
    new_tab_sync_id, remove_sync_handler, run_on_all_windows, run_on_all_windows_async,
    sync_tab_subtitle, uninit, with_tab_swap_in_flight,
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

/// The Option<string> read (null OR absent → None — the Q2112
/// aItemId / the Q2113 getAttribute-value mirrors).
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

/// The Option<u64> read (null OR absent → None — the Q2115
/// querySelector-result mirror).
fn f_opt_u64(call: &Value, key: &str) -> Option<u64> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_u64()
                .unwrap_or_else(|| panic!("the trace carries the optional u64 {key}")),
        ),
    }
}

fn f_str_array(call: &Value, key: &str) -> Vec<String> {
    serde_json::from_value(call[key].clone())
        .unwrap_or_else(|_| panic!("the trace carries the string array {key}"))
}

/// The string-keyed fact map (absent key → the EMPTY map — the
/// mirror default model; the answer-table keys ride as the JSON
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

/// The Q2095 browserWindowsList wiring — the generic collect (the
/// slice copy; order preserved). No legs — the port is PURE.
pub(in crate::host::equivalence) fn wire_window_sync_browser_windows_list(
    spec: &TraceSpec,
) -> Verdict {
    let windows: Vec<u64> = serde_json::from_value(spec.call["windows"].clone())
        .expect("the browser-windows-list trace carries the windows array");
    let collected = browser_windows_list(windows);
    let answer_json = Value::Array(collected.into_iter().map(Value::from).collect());
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer_json),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2096 firstSyncedWindow wiring — the FIRST yielded window or
/// null (the for-loop returns the FIRST element; #browserWindows is
/// a custom iterable — the yielded windows ride as a slice). No legs.
pub(in crate::host::equivalence) fn wire_window_sync_first_synced_window(
    spec: &TraceSpec,
) -> Verdict {
    let windows: Vec<u64> = serde_json::from_value(spec.call["windows"].clone())
        .expect("the first-synced-window trace carries the windows array");
    let answer = first_synced_window(&windows);
    let answer_json = match answer {
        Some(win) => Value::from(*win),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer_json),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2097 init wiring — the sync bootstrap (the GUARD + set +
/// OBSERVING loop — the flag set BEFORE the loop; OBSERVING VERBATIM
/// in order; the already-initialized guard SILENT — 0 legs).
pub(in crate::host::equivalence) fn wire_window_sync_init(spec: &TraceSpec) -> Verdict {
    let mut initialized = f_bool(&spec.call, "initialized");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    init(&mut initialized, {
        let l = legs.clone();
        move |topic: &str| {
            l.borrow_mut().push(format!("add_observer:{topic}"));
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(initialized)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2098 uninit wiring — the sync teardown (the GUARD + clear +
/// OBSERVING loop mirror of init — the flag cleared BEFORE the loop;
/// the uninitialized guard SILENT — 0 legs).
pub(in crate::host::equivalence) fn wire_window_sync_uninit(spec: &TraceSpec) -> Verdict {
    let mut initialized = f_bool(&spec.call, "initialized");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    uninit(&mut initialized, {
        let l = legs.clone();
        move |topic: &str| {
            l.borrow_mut().push(format!("remove_observer:{topic}"));
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(initialized)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2099 log wiring — the debug logger (the flag guard + the
/// VERBATIM prefix «ZenWindowSync:» + the SPREAD args; disabled →
/// silence — the emit leg NEVER rides).
pub(in crate::host::equivalence) fn wire_window_sync_log(spec: &TraceSpec) -> Verdict {
    let g_should_log = f_bool(&spec.call, "g_should_log");
    let args = f_str_array(&spec.call, "args");
    let args_ref: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let emitted: Rc<RefCell<Option<Vec<String>>>> = Rc::new(RefCell::new(None));
    log(g_should_log, &args_ref, {
        let l = legs.clone();
        let e = emitted.clone();
        move |payload: Vec<String>| {
            *e.borrow_mut() = Some(payload);
            l.borrow_mut().push("emit".to_string());
        }
    });
    let observed = legs.borrow().clone();
    let answer_json = match emitted.borrow().clone() {
        Some(payload) => Value::Array(payload.into_iter().map(Value::from).collect()),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer_json),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2103 newTabSyncId wiring — the TEMPLATE with the LEFT-TO-
/// RIGHT evaluation (the stamp FIRST — the leg ORDER pins it); the
/// .slice(1,-1) strips the UUID braces (a short string yields «» —
/// the JS slice never panics).
pub(in crate::host::equivalence) fn wire_window_sync_new_tab_sync_id(spec: &TraceSpec) -> Verdict {
    let stamp = f_u64(&spec.call, "date_now_value");
    let uuid = f_str(&spec.call, "uuid_value");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = new_tab_sync_id(
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("date_now".to_string());
                stamp
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push("generate_uuid".to_string());
                uuid.clone()
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::String(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2104 runOnAllWindows wiring — the TWO-LEG filter with the
/// IDENTITY leg SHORT-CIRCUITING the closing read + the TRUTHY EARLY
/// RETURN (the fixture callback values are TRUTHY or ABSENT — the
/// presence model equals the truthiness model for the fixtures) + the
/// null fallback.
pub(in crate::host::equivalence) fn wire_window_sync_run_on_all_windows(
    spec: &TraceSpec,
) -> Verdict {
    let windows: Vec<u64> = serde_json::from_value(spec.call["windows"].clone())
        .expect("the run-on-all-windows trace carries the windows array");
    let a_window = f_u64(&spec.call, "a_window");
    let closing_answers = map_of::<bool>(&spec.call, "closing_answers");
    let callback_answers = map_of::<u64>(&spec.call, "callback_answers");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = run_on_all_windows(
        &windows,
        &a_window,
        {
            let l = legs.clone();
            move |win: &u64| -> bool {
                l.borrow_mut().push(format!("is_closing:{win}"));
                closing_answers
                    .get(&win.to_string())
                    .copied()
                    .unwrap_or(false)
            }
        },
        {
            let l = legs.clone();
            move |win: &u64| -> Option<u64> {
                l.borrow_mut().push(format!("callback:{win}"));
                callback_answers.get(&win.to_string()).copied()
            }
        },
    );
    let observed = legs.borrow().clone();
    let answer_json = match answer {
        Some(value) => Value::from(value),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer_json),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2105 runOnAllWindowsAsync wiring — the TWO-LEG filter (NO
/// early return — the callback runs per visited window; the result
/// is ALWAYS null — the port returns ()).
pub(in crate::host::equivalence) fn wire_window_sync_run_on_all_windows_async(
    spec: &TraceSpec,
) -> Verdict {
    let windows: Vec<u64> = serde_json::from_value(spec.call["windows"].clone())
        .expect("the run-on-all-windows-async trace carries the windows array");
    let a_window = f_u64(&spec.call, "a_window");
    let closing_answers = map_of::<bool>(&spec.call, "closing_answers");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    run_on_all_windows_async(
        &windows,
        &a_window,
        {
            let l = legs.clone();
            move |win: &u64| -> bool {
                l.borrow_mut().push(format!("is_closing:{win}"));
                closing_answers
                    .get(&win.to_string())
                    .copied()
                    .unwrap_or(false)
            }
        },
        {
            let l = legs.clone();
            move |win: &u64| {
                l.borrow_mut().push(format!("callback:{win}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2108 addSyncHandler wiring — the || chain SHORT-CIRCUITS: a
/// falsy handler NEVER reaches has (0 legs); the Set has-guard
/// against dups (the existing handler → has leg ONLY).
pub(in crate::host::equivalence) fn wire_window_sync_add_sync_handler(spec: &TraceSpec) -> Verdict {
    let a_handler = f_opt_u64(&spec.call, "a_handler");
    let has_answers = map_of::<bool>(&spec.call, "has_answers");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    add_sync_handler(
        a_handler.as_ref(),
        {
            let l = legs.clone();
            move |handler: &u64| -> bool {
                l.borrow_mut().push(format!("has:{handler}"));
                has_answers
                    .get(&handler.to_string())
                    .copied()
                    .unwrap_or(false)
            }
        },
        {
            let l = legs.clone();
            move |handler: &u64| {
                l.borrow_mut().push(format!("add:{handler}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2109 removeSyncHandler wiring — the delete seam, NO guard (the
/// asymmetry with add is the JS's).
pub(in crate::host::equivalence) fn wire_window_sync_remove_sync_handler(
    spec: &TraceSpec,
) -> Verdict {
    let a_handler = f_u64(&spec.call, "a_handler");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    remove_sync_handler(&a_handler, {
        let l = legs.clone();
        move |handler: &u64| {
            l.borrow_mut().push(format!("delete:{handler}"));
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2110 handleNextEventInternal wiring — the PORT-OWNED template
/// `on_{type}` + the typeof-function existence check + the throw leg +
/// the dispatch (the result PROPAGATES as-is). Result<R, String>:
/// Ok(dispatch) → the value rides AS-IS; Err → the VERBATIM message
/// rides as the result string (the encoding FIXED by the b118 probe
/// witness — NO pre-existing wire precedent for a port-level Result).
pub(in crate::host::equivalence) fn wire_window_sync_handle_next_event_internal(
    spec: &TraceSpec,
) -> Verdict {
    let event_type = f_str(&spec.call, "event_type");
    let event = f_u64(&spec.call, "event");
    let handler_exists_answers = map_of::<bool>(&spec.call, "handler_exists_answers");
    let dispatch_result = spec.call["dispatch_result"].clone();
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let result = handle_next_event_internal(
        &event_type,
        event,
        {
            let l = legs.clone();
            move |handler_name: &str| -> bool {
                l.borrow_mut()
                    .push(format!("handler_exists:{handler_name}"));
                handler_exists_answers
                    .get(handler_name)
                    .copied()
                    .unwrap_or(false)
            }
        },
        {
            let l = legs.clone();
            move |handler_name: &str, _event: u64| -> Value {
                l.borrow_mut().push(format!("dispatch:{handler_name}"));
                dispatch_result.clone()
            }
        },
    );
    let observed = legs.borrow().clone();
    let answer_json = match result {
        Ok(value) => value,
        Err(message) => Value::String(message),
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer_json),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2112 getItemFromWindow wiring — the !aItemId FALSY guard
/// (null/«» falsy → null — 0 legs; «0» is a NON-EMPTY string →
/// TRUTHY → the lookup RUNS) + the getElementById leg.
pub(in crate::host::equivalence) fn wire_window_sync_get_item_from_window(
    spec: &TraceSpec,
) -> Verdict {
    let a_window = f_u64(&spec.call, "a_window");
    let a_item_id = f_opt_str(&spec.call, "a_item_id");
    let element_answers = map_of::<u64>(&spec.call, "element_answers");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = get_item_from_window(a_window, a_item_id.as_deref(), {
        let l = legs.clone();
        move |win: u64, item_id: &str| -> Option<u64> {
            l.borrow_mut()
                .push(format!("get_element_by_id:{win}:{item_id}"));
            element_answers.get(item_id).copied()
        }
    });
    let observed = legs.borrow().clone();
    let answer_json = match answer {
        Some(element) => Value::from(element),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer_json),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2113 maybeSyncAttributeChange wiring — the hasAttribute guard
/// on the ORIGINAL + the get-then-set (the ARGUMENT evaluates FIRST —
/// left-to-right; the value flows as Option — None = JS null rides the
/// leg as «null») or the else-branch removeAttribute.
pub(in crate::host::equivalence) fn wire_window_sync_maybe_sync_attribute_change(
    spec: &TraceSpec,
) -> Verdict {
    let orig = f_u64(&spec.call, "a_original_item");
    let target = f_u64(&spec.call, "a_target_item");
    let name = f_str(&spec.call, "a_attribute_name");
    let has_result = f_bool(&spec.call, "has_result");
    let get_result = f_opt_str(&spec.call, "get_result");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    maybe_sync_attribute_change(
        orig,
        target,
        &name,
        {
            let l = legs.clone();
            move |item: u64, attr: &str| -> bool {
                l.borrow_mut().push(format!("has_attribute:{item}:{attr}"));
                has_result
            }
        },
        {
            let l = legs.clone();
            let g = get_result.clone();
            move |item: u64, attr: &str| -> Option<String> {
                l.borrow_mut().push(format!("get_attribute:{item}:{attr}"));
                g.clone()
            }
        },
        {
            let l = legs.clone();
            move |item: u64, attr: &str, value: Option<&str>| {
                l.borrow_mut().push(format!(
                    "set_attribute:{item}:{attr}:{}",
                    value.unwrap_or("null")
                ));
            }
        },
        {
            let l = legs.clone();
            move |item: u64, attr: &str| {
                l.borrow_mut()
                    .push(format!("remove_attribute:{item}:{attr}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2115 syncTabSubtitle wiring — the getAttribute on the
/// ORIGINAL, the querySelector on the TARGET, the element TRUTHINESS
/// guard, and the setArgs with the TRUTHINESS fallback subLabel ||
/// «zen-default-pinned» (the VERBATIM l10n key «tabSubtitle» rides
/// port-side — the leg carries the window + target + value).
pub(in crate::host::equivalence) fn wire_window_sync_sync_tab_subtitle(
    spec: &TraceSpec,
) -> Verdict {
    let win = f_u64(&spec.call, "a_window");
    let orig = f_u64(&spec.call, "a_original_item");
    let target = f_u64(&spec.call, "a_target_item");
    let get_result = f_opt_str(&spec.call, "get_result");
    let query_result = f_opt_u64(&spec.call, "query_result");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    sync_tab_subtitle(
        win,
        orig,
        target,
        {
            let l = legs.clone();
            let g = get_result.clone();
            move |item: u64, attr: &str| -> Option<String> {
                l.borrow_mut().push(format!("get_attribute:{item}:{attr}"));
                g.clone()
            }
        },
        {
            let l = legs.clone();
            move |item: u64, selector: &str| -> Option<u64> {
                l.borrow_mut()
                    .push(format!("query_selector:{item}:{selector}"));
                query_result
            }
        },
        {
            let l = legs.clone();
            move |w: u64, target_label: u64, _key: &str, value: &str| {
                l.borrow_mut()
                    .push(format!("set_l10n_args:{w}:{target_label}:{value}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2119 enqueueSwap wiring — the #swapQueue.then leg (the
/// callback REGISTERS; the host owns the scheduling) + the
/// swap.catch(console.error) leg + the #swapQueue STATE WRITE + the
/// `return swap;` — the ORIGINAL handle RETURNS (NOT the catch
/// chain). Legs in the EXACT order (then → catch → setQueue).
pub(in crate::host::equivalence) fn wire_window_sync_enqueue_swap(spec: &TraceSpec) -> Verdict {
    let swap_handle = f_u64(&spec.call, "swap_handle");
    let next_queue_handle = f_u64(&spec.call, "next_queue_handle");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = enqueue_swap(
        || {},
        {
            let l = legs.clone();
            move |_callback: &mut dyn FnMut()| -> u64 {
                l.borrow_mut().push("queue_then".to_string());
                swap_handle
            }
        },
        {
            let l = legs.clone();
            move |swap: u64| -> u64 {
                l.borrow_mut().push(format!("queue_catch:{swap}"));
                next_queue_handle
            }
        },
        {
            let l = legs.clone();
            move |queue: u64| {
                l.borrow_mut().push(format!("set_queue:{queue}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2120 withTabSwapInFlight wiring — the add leg + the callback
/// leg + the FINALLY delete leg (ALWAYS runs) + the callback result
/// FLOWS OUT. Legs in the EXACT order (add → callback → delete).
pub(in crate::host::equivalence) fn wire_window_sync_with_tab_swap_in_flight(
    spec: &TraceSpec,
) -> Verdict {
    let tab_id = f_u64(&spec.call, "tab_id");
    let callback_result = spec.call["callback_result"].clone();
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = with_tab_swap_in_flight(
        tab_id,
        {
            let l = legs.clone();
            move |tab: u64| {
                l.borrow_mut().push(format!("add_inflight:{tab}"));
            }
        },
        {
            let l = legs.clone();
            move || -> Value {
                l.borrow_mut().push("callback".to_string());
                callback_result.clone()
            }
        },
        {
            let l = legs.clone();
            move |tab: u64| {
                l.borrow_mut().push(format!("delete_inflight:{tab}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
