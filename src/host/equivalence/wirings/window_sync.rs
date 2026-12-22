// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The WINDOW-SYNC family wirings — INTEGRATION-118 + INTEGRATION-119
//! (the ZenWindowSync family: slice 1 — the sync INFRASTRUCTURE, the
//! SIXTEEN DONE ports of INTEGRATION-118, 47 trace cells; slice 2 —
//! the sync STATE + EVENTS, the SIXTEEN DONE ports of INTEGRATION-119
//! — nine in `zen::sessionstore::zen_window_sync` + seven in
//! `zen::sessionstore::zen_window_sync_handlers`, 44 trace cells).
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
//! The slice-2 leg conventions (INTEGRATION-119): the DELEGATION
//! ports ride the run-seam leg run_on_all_windows:{a_window|«null»} —
//! Q2138/Q2139 pass aWindow NULL (the identity leg NEVER skips);
//! Q2118 carries the item's OWN window (the identity skip is a PLAIN
//! check — no leg — the Q2104 precedent) + the closing filter legs
//! is_closing:{win}; the per-window legs get_item_from_window:{win}:
//! {id} / sync_item_with_original:{a_item}:{target|«null»}:{win}:
//! {flags} / set_initial_state:{target}:{url}:{title|«null»}:
//! {image|«null»} / propagate_workspaces:{win}:{workspaces} — the
//! entry/initial-state fields FLATTEN into the leg (the data
//! contracts ride port-side — the PinnedEntry/PinnedInitialState
//! literals are reconstructed in the wire, NO separate leg);
//! Q2130 COMPOSES the real Q2112 port for the item lookup (the
//! falsy-id guard is the sibling's — the inner DOM leg
//! get_element_by_id:{win}:{id} rides ONLY for a truthy id) + the
//! filter seam filter:{item|«null»} — a filter-TRUE on the MISSING
//! item returns undefined (FALSY) — the loop CONTINUES (the
//! :1135-1137 key edge); the handler-family legs contents_visible:
//! {target} / maybe_edit_all_tabs_entry_image:{target} /
//! delegate_generic_sync_event:{event}:{flag} / resolve /
//! on_tab_move:{event} — the FLAGS ride VERBATIM (MOVE=4, ICON=2,
//! LABEL=1, ICON|LABEL=3 — computed from the constants IN the port);
//! the cache legs linked_browser:{tab} / permanent_key:{browser} /
//! cache_get:{key} / history_of:{state} / entries_of:{history} /
//! clone_into:{history} — the CONDITION checks ENTRIES (an empty
//! array is STILL truthy in JS) but the CLONE clones the HISTORY
//! (the condition/clone-target asymmetry — QUIRK KEPT); the flush
//! legs linked_browser:{tab} / has_attribute:{tab}:pending /
//! flush:{browser} — the || SHORT-CIRCUIT: the absent browser NEVER
//! reaches the attribute read.
//!
//! The slice-2 result encodings (data contracts — FIXED by the b119
//! probe witness): TabEntriesFromCache Cloned(h) -> {"cloned": h},
//! Empty -> {"entries": []} (the VERBATIM fallback object);
//! FlushTabStateOutcome Resolved -> {"resolved": true}, Flushed(h) ->
//! {"flushed": h}; the void ports -> null; the pass-through ports ->
//! the fixture result value.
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
    get_active_tab_from_other_windows, get_item_from_window, get_tab_entries_from_cache,
    handle_next_event_internal, init, log, maybe_flush_tab_state, maybe_sync_attribute_change,
    new_tab_sync_id, on_tab_added_to_essentials, on_tab_removed_from_essentials,
    propagate_workspaces_to_all_windows, remove_sync_handler, run_on_all_windows,
    run_on_all_windows_async, set_pinned_initial_state, set_pinned_url, sync_item_for_all_windows,
    sync_tab_subtitle, uninit, with_tab_swap_in_flight, FlushTabStateOutcome, PinnedEntry,
    PinnedInitialState, TabEntriesFromCache,
};
use crate::zen::sessionstore::zen_window_sync_handlers::{
    delegate_generic_sync_event, on_tab_group_moved, on_tab_group_update, on_tab_move,
    on_tab_ungrouped, on_zen_tab_icon_changed, on_zen_tab_label_changed,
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
// ================================================================
// the slice-2 wire functions (INTEGRATION-119 — the 16 ports: the
// sync STATE + EVENTS; the trace-family order)
// ================================================================

/// The Q2118 syncItemForAllWindows wiring — the run-seam DELEGATION
/// (aWindow = the item's OWN window — the identity skip is a PLAIN
/// check, NO leg — the Q2104 precedent) + the per-window item-then-
/// sync legs (the JS arguments evaluate LEFT TO RIGHT — the item leg
/// BEFORE the sync leg; the target flows as «null» when absent).
pub(in crate::host::equivalence) fn wire_window_sync_sync_item_for_all_windows(
    spec: &TraceSpec,
) -> Verdict {
    let a_item = f_u64(&spec.call, "a_item");
    let item_window = f_u64(&spec.call, "item_window");
    let item_id = f_u64(&spec.call, "item_id");
    let flags = f_u64(&spec.call, "flags");
    let windows: Vec<u64> = serde_json::from_value(spec.call["windows"].clone())
        .expect("the sync-item-for-all-windows trace carries the windows array");
    let closing_answers = map_of::<bool>(&spec.call, "closing_answers");
    let item_answers = map_of::<u64>(&spec.call, "item_answers");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    sync_item_for_all_windows(
        a_item,
        item_window,
        item_id,
        flags,
        {
            let l = legs.clone();
            move |a_window: u64, callback: &mut dyn FnMut(u64)| {
                l.borrow_mut()
                    .push(format!("run_on_all_windows:{a_window}"));
                for win in &windows {
                    if win == &a_window {
                        // the identity skip is PLAIN — no leg (the Q2104 precedent).
                        continue;
                    }
                    l.borrow_mut().push(format!("is_closing:{win}"));
                    if !closing_answers
                        .get(&win.to_string())
                        .copied()
                        .unwrap_or(false)
                    {
                        callback(*win);
                    }
                }
            }
        },
        {
            let l = legs.clone();
            move |win: u64, id: u64| -> Option<u64> {
                l.borrow_mut()
                    .push(format!("get_item_from_window:{win}:{id}"));
                item_answers.get(&win.to_string()).copied()
            }
        },
        {
            let l = legs.clone();
            move |item: u64, target: Option<u64>, win: u64, flags_v: u64| {
                let t = match target {
                    Some(v) => v.to_string(),
                    None => "null".to_string(),
                };
                l.borrow_mut().push(format!(
                    "sync_item_with_original:{item}:{t}:{win}:{flags_v}"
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

/// The Q2130 getActiveTabFromOtherWindows wiring — the COMPOSITION
/// with the REAL Q2104 filter port (the identity skip PLAIN — no leg)
/// and the getItemFromWindow seam wired to the REAL Q2112 port (the
/// falsy-id guard is the sibling's — null/«» -> NO DOM leg) and the
/// filter seam (a filter-TRUE on the MISSING item returns undefined —
/// FALSY — the loop CONTINUES, the :1135-1137 key edge).
pub(in crate::host::equivalence) fn wire_window_sync_get_active_tab_from_other_windows(
    spec: &TraceSpec,
) -> Verdict {
    let windows: Vec<u64> = serde_json::from_value(spec.call["windows"].clone())
        .expect("the get-active-tab-from-other-windows trace carries the windows array");
    let a_window = f_u64(&spec.call, "a_window");
    let a_tab_id = f_opt_str(&spec.call, "a_tab_id");
    let closing_answers = map_of::<bool>(&spec.call, "closing_answers");
    let element_answers = map_of::<u64>(&spec.call, "element_answers");
    let filter_answers = map_of::<bool>(&spec.call, "filter_answers");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = get_active_tab_from_other_windows(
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
        a_tab_id.as_deref(),
        {
            let l = legs.clone();
            move |win: &u64, item_id: Option<&str>| -> Option<u64> {
                let ea = element_answers.clone();
                get_item_from_window(*win, item_id, {
                    let l2 = l.clone();
                    move |w: u64, id: &str| -> Option<u64> {
                        l2.borrow_mut().push(format!("get_element_by_id:{w}:{id}"));
                        ea.get(&format!("{w}:{id}")).copied()
                    }
                })
            }
        },
        {
            let l = legs.clone();
            move |item: &Option<u64>| -> bool {
                match item {
                    Some(v) => {
                        l.borrow_mut().push(format!("filter:{v}"));
                        filter_answers.get(&v.to_string()).copied().unwrap_or(false)
                    }
                    None => {
                        l.borrow_mut().push("filter:null".to_string());
                        filter_answers.get("null").copied().unwrap_or(false)
                    }
                }
            }
        },
    );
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

/// The Q2133 delegateGenericSyncEvent wiring — the && SHORT-CIRCUIT
/// (the flag false -> the pinned read NEVER happens — 0 is_pinned
/// legs) + the Q2118 delegation leg (the flags ride VERBATIM).
pub(in crate::host::equivalence) fn wire_window_sync_delegate_generic_sync_event(
    spec: &TraceSpec,
) -> Verdict {
    let event_target = f_u64(&spec.call, "event_target");
    let g_sync_only_pinned_tabs = f_bool(&spec.call, "g_sync_only_pinned_tabs");
    let flags = f_u64(&spec.call, "flags") as u32;
    let is_pinned_answers = map_of::<bool>(&spec.call, "is_pinned_answers");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    delegate_generic_sync_event(
        event_target,
        g_sync_only_pinned_tabs,
        flags,
        {
            let l = legs.clone();
            move |target: u64| -> bool {
                l.borrow_mut().push(format!("is_pinned:{target}"));
                is_pinned_answers
                    .get(&target.to_string())
                    .copied()
                    .unwrap_or(false)
            }
        },
        {
            let l = legs.clone();
            move |target: u64, flags_v: u32| {
                l.borrow_mut()
                    .push(format!("sync_item_for_all_windows:{target}:{flags_v}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2134 getTabEntriesFromCache wiring — the linkedBrowser
/// TRUTHINESS guard + the permanentKey read + the TabStateCache.get
/// leg + the optional chain + the CLONE-vs-EMPTY branches. QUIRK
/// KEPT: the CONDITION checks ENTRIES (presence — an EMPTY array is
/// STILL truthy in JS) but the CLONE clones the HISTORY (the
/// clone_into leg carries the HISTORY handle).
pub(in crate::host::equivalence) fn wire_window_sync_get_tab_entries_from_cache(
    spec: &TraceSpec,
) -> Verdict {
    let tab = f_u64(&spec.call, "a_tab");
    let linked_browser_answers = map_of::<u64>(&spec.call, "linked_browser_answers");
    let permanent_key_answers = map_of::<u64>(&spec.call, "permanent_key_answers");
    let cache_get_answers = map_of::<u64>(&spec.call, "cache_get_answers");
    let history_of_answers = map_of::<u64>(&spec.call, "history_of_answers");
    let entries_of_answers = map_of::<u64>(&spec.call, "entries_of_answers");
    let clone_into_answers = map_of::<u64>(&spec.call, "clone_into_answers");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = get_tab_entries_from_cache(
        tab,
        {
            let l = legs.clone();
            move |t: u64| -> Option<u64> {
                l.borrow_mut().push(format!("linked_browser:{t}"));
                linked_browser_answers.get(&t.to_string()).copied()
            }
        },
        {
            let l = legs.clone();
            move |browser: u64| -> u64 {
                l.borrow_mut().push(format!("permanent_key:{browser}"));
                permanent_key_answers
                    .get(&browser.to_string())
                    .copied()
                    .unwrap_or(0)
            }
        },
        {
            let l = legs.clone();
            move |key: u64| -> Option<u64> {
                l.borrow_mut().push(format!("cache_get:{key}"));
                cache_get_answers.get(&key.to_string()).copied()
            }
        },
        {
            let l = legs.clone();
            move |state: u64| -> Option<u64> {
                l.borrow_mut().push(format!("history_of:{state}"));
                history_of_answers.get(&state.to_string()).copied()
            }
        },
        {
            let l = legs.clone();
            move |history: u64| -> Option<u64> {
                l.borrow_mut().push(format!("entries_of:{history}"));
                entries_of_answers.get(&history.to_string()).copied()
            }
        },
        {
            let l = legs.clone();
            move |history: u64| -> u64 {
                l.borrow_mut().push(format!("clone_into:{history}"));
                clone_into_answers
                    .get(&history.to_string())
                    .copied()
                    .unwrap_or(0)
            }
        },
    );
    let observed = legs.borrow().clone();
    let answer_json = match answer {
        TabEntriesFromCache::Cloned(handle) => {
            let mut m = serde_json::Map::new();
            m.insert("cloned".to_string(), Value::from(handle));
            Value::Object(m)
        }
        TabEntriesFromCache::Empty => {
            let mut m = serde_json::Map::new();
            m.insert("entries".to_string(), Value::Array(vec![]));
            Value::Object(m)
        }
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer_json),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2135 maybeFlushTabState wiring — the || SHORT-CIRCUIT guard
/// (the absent browser NEVER reads the attribute) + the VERBATIM
/// «pending» attribute + the flush seam.
pub(in crate::host::equivalence) fn wire_window_sync_maybe_flush_tab_state(
    spec: &TraceSpec,
) -> Verdict {
    let tab = f_u64(&spec.call, "a_tab");
    let linked_browser_answers = map_of::<u64>(&spec.call, "linked_browser_answers");
    let pending_answers = map_of::<bool>(&spec.call, "pending_answers");
    let flush_answers = map_of::<u64>(&spec.call, "flush_answers");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = maybe_flush_tab_state(
        tab,
        {
            let l = legs.clone();
            move |t: u64| -> Option<u64> {
                l.borrow_mut().push(format!("linked_browser:{t}"));
                linked_browser_answers.get(&t.to_string()).copied()
            }
        },
        {
            let l = legs.clone();
            move |t: u64, name: &str| -> bool {
                l.borrow_mut().push(format!("has_attribute:{t}:{name}"));
                pending_answers
                    .get(&t.to_string())
                    .copied()
                    .unwrap_or(false)
            }
        },
        {
            let l = legs.clone();
            move |browser: u64| -> u64 {
                l.borrow_mut().push(format!("flush:{browser}"));
                flush_answers
                    .get(&browser.to_string())
                    .copied()
                    .unwrap_or(0)
            }
        },
    );
    let observed = legs.borrow().clone();
    let answer_json = match answer {
        FlushTabStateOutcome::Resolved => {
            let mut m = serde_json::Map::new();
            m.insert("resolved".to_string(), Value::Bool(true));
            Value::Object(m)
        }
        FlushTabStateOutcome::Flushed(handle) => {
            let mut m = serde_json::Map::new();
            m.insert("flushed".to_string(), Value::from(handle));
            Value::Object(m)
        }
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer_json),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2137 setPinnedUrl wiring — the this.log leg with the
/// VERBATIM template «Setting pinned url for tab ${aTab.id}» + the
/// setPinnedInitialState DELEGATION leg (the entry { url, title }
/// FLATTENS into the leg; the image handle rides as «null» when
/// absent).
pub(in crate::host::equivalence) fn wire_window_sync_set_pinned_url(spec: &TraceSpec) -> Verdict {
    let tab_id = f_u64(&spec.call, "a_tab_id");
    let static_label = f_opt_str(&spec.call, "static_label");
    let a_url = f_str(&spec.call, "a_url");
    let a_image = f_opt_u64(&spec.call, "a_image");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    set_pinned_url(
        tab_id,
        static_label,
        &a_url,
        a_image,
        {
            let l = legs.clone();
            move |msg: &str| {
                l.borrow_mut().push(format!("log:{msg}"));
            }
        },
        {
            let l = legs.clone();
            move |tid: u64, entry: &PinnedEntry, img: Option<u64>| {
                let title = match &entry.title {
                    Some(t) => t.clone(),
                    None => "null".to_string(),
                };
                let image = match img {
                    Some(v) => v.to_string(),
                    None => "null".to_string(),
                };
                l.borrow_mut().push(format!(
                    "set_pinned_initial_state:{tid}:{}:{title}:{image}",
                    entry.url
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

/// The Q2138 setPinnedInitialState wiring — the run-seam with
/// aWindow NULL (the identity leg NEVER skips — EVERY non-closing
/// window is visited), the per-window item leg, the TRUTHY guard
/// and the _zenPinnedInitialState property WRITE leg (the
/// flattened initial-state fields; the entry literal rides
/// port-side — the wire reconstructs it from the flattened facts).
pub(in crate::host::equivalence) fn wire_window_sync_set_pinned_initial_state(
    spec: &TraceSpec,
) -> Verdict {
    let tab_id = f_u64(&spec.call, "tab_id");
    let entry_url = f_str(&spec.call, "entry_url");
    let entry_title = f_opt_str(&spec.call, "entry_title");
    let image = f_opt_u64(&spec.call, "image");
    let windows: Vec<u64> = serde_json::from_value(spec.call["windows"].clone())
        .expect("the set-pinned-initial-state trace carries the windows array");
    let closing_answers = map_of::<bool>(&spec.call, "closing_answers");
    let item_answers = map_of::<u64>(&spec.call, "item_answers");
    let entry = PinnedEntry {
        url: entry_url,
        title: entry_title,
    };
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    set_pinned_initial_state(
        tab_id,
        &entry,
        image,
        {
            let l = legs.clone();
            move |callback: &mut dyn FnMut(u64)| {
                l.borrow_mut().push("run_on_all_windows:null".to_string());
                for win in &windows {
                    l.borrow_mut().push(format!("is_closing:{win}"));
                    if !closing_answers
                        .get(&win.to_string())
                        .copied()
                        .unwrap_or(false)
                    {
                        callback(*win);
                    }
                }
            }
        },
        {
            let l = legs.clone();
            move |win: u64, tid: u64| -> Option<u64> {
                l.borrow_mut()
                    .push(format!("get_item_from_window:{win}:{tid}"));
                item_answers.get(&win.to_string()).copied()
            }
        },
        {
            let l = legs.clone();
            move |target: u64, state: &PinnedInitialState| {
                let title = match &state.entry.title {
                    Some(t) => t.clone(),
                    None => "null".to_string(),
                };
                let img = match state.image {
                    Some(v) => v.to_string(),
                    None => "null".to_string(),
                };
                l.borrow_mut().push(format!(
                    "set_initial_state:{target}:{}:{title}:{img}",
                    state.entry.url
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

/// The Q2139 propagateWorkspacesToAllWindows wiring — the run-seam
/// with aWindow NULL + the per-window gZenWorkspaces.propagateWorkspaces
/// leg (the property chain is host-side — ONE leg per call site, the
/// B236 l10n-chain precedent); the workspaces handle rides the leg.
pub(in crate::host::equivalence) fn wire_window_sync_propagate_workspaces_to_all_windows(
    spec: &TraceSpec,
) -> Verdict {
    let a_workspaces = f_u64(&spec.call, "a_workspaces");
    let windows: Vec<u64> = serde_json::from_value(spec.call["windows"].clone())
        .expect("the propagate-workspaces trace carries the windows array");
    let closing_answers = map_of::<bool>(&spec.call, "closing_answers");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    propagate_workspaces_to_all_windows(
        a_workspaces,
        {
            let l = legs.clone();
            move |callback: &mut dyn FnMut(u64)| {
                l.borrow_mut().push("run_on_all_windows:null".to_string());
                for win in &windows {
                    l.borrow_mut().push(format!("is_closing:{win}"));
                    if !closing_answers
                        .get(&win.to_string())
                        .copied()
                        .unwrap_or(false)
                    {
                        callback(*win);
                    }
                }
            }
        },
        {
            let l = legs.clone();
            move |win: u64, workspaces: u64| {
                l.borrow_mut()
                    .push(format!("propagate_workspaces:{win}:{workspaces}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2144 on_ZenTabIconChanged wiring — the optional-chain guard
/// (the host models the whole chain as ONE truthy-bool read — an
/// absent target NEVER reads the property; falsy -> early return) +
/// the maybeEditAllTabsEntryImage leg (receives the TARGET — the
/// asymmetry with the label sibling) + the delegate with the
/// VERBATIM ICON flag (2). Order: guard -> edit -> delegate.
pub(in crate::host::equivalence) fn wire_window_sync_on_zen_tab_icon_changed(
    spec: &TraceSpec,
) -> Verdict {
    let event = f_u64(&spec.call, "event");
    let target = f_u64(&spec.call, "target");
    let contents_visible_answers = map_of::<bool>(&spec.call, "contents_visible_answers");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    on_zen_tab_icon_changed(
        event,
        target,
        {
            let l = legs.clone();
            move |t: u64| -> bool {
                l.borrow_mut().push(format!("contents_visible:{t}"));
                contents_visible_answers
                    .get(&t.to_string())
                    .copied()
                    .unwrap_or(false)
            }
        },
        {
            let l = legs.clone();
            move |t: u64| {
                l.borrow_mut()
                    .push(format!("maybe_edit_all_tabs_entry_image:{t}"));
            }
        },
        {
            let l = legs.clone();
            move |ev: u64, flag: u32| {
                l.borrow_mut()
                    .push(format!("delegate_generic_sync_event:{ev}:{flag}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2145 on_ZenTabLabelChanged wiring — the SAME optional-chain
/// guard + the delegate with the VERBATIM LABEL flag (1) and NO edit
/// leg (the asymmetry with the icon sibling is the JS's).
pub(in crate::host::equivalence) fn wire_window_sync_on_zen_tab_label_changed(
    spec: &TraceSpec,
) -> Verdict {
    let event = f_u64(&spec.call, "event");
    let target = f_u64(&spec.call, "target");
    let contents_visible_answers = map_of::<bool>(&spec.call, "contents_visible_answers");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    on_zen_tab_label_changed(
        event,
        target,
        {
            let l = legs.clone();
            move |t: u64| -> bool {
                l.borrow_mut().push(format!("contents_visible:{t}"));
                contents_visible_answers
                    .get(&t.to_string())
                    .copied()
                    .unwrap_or(false)
            }
        },
        {
            let l = legs.clone();
            move |ev: u64, flag: u32| {
                l.borrow_mut()
                    .push(format!("delegate_generic_sync_event:{ev}:{flag}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2148 on_TabMove wiring — the delegate runs FIRST (the order
/// pins it), its result is DISCARDED (the seam is void), and the
/// returned value is the Promise.resolve() seam's result (the host
/// owns the Promise; the B133 linearization — the port is SYNC, the
/// host chains). The MOVE flag is VERBATIM (4).
pub(in crate::host::equivalence) fn wire_window_sync_on_tab_move(spec: &TraceSpec) -> Verdict {
    let event = f_u64(&spec.call, "event");
    let resolve_value = spec.call["resolve_value"].clone();
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = on_tab_move(
        event,
        {
            let l = legs.clone();
            move |ev: u64, flag: u32| {
                l.borrow_mut()
                    .push(format!("delegate_generic_sync_event:{ev}:{flag}"));
            }
        },
        {
            let l = legs.clone();
            move || -> Value {
                l.borrow_mut().push("resolve".to_string());
                resolve_value
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2151 on_TabAddedToEssentials wiring — `return
/// this.on_TabMove(aEvent);` — the PURE pass-through: the single
/// on_tab_move leg + the result FLOWS OUT unchanged.
pub(in crate::host::equivalence) fn wire_window_sync_on_tab_added_to_essentials(
    spec: &TraceSpec,
) -> Verdict {
    let event = f_u64(&spec.call, "event");
    let move_result = spec.call["on_tab_move_result"].clone();
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = on_tab_added_to_essentials(event, {
        let l = legs.clone();
        move |ev: u64| -> Value {
            l.borrow_mut().push(format!("on_tab_move:{ev}"));
            move_result
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2152 on_TabRemovedFromEssentials wiring — the SAME pure
/// pass-through (the twin of Q2151 — both delegate to on_TabMove).
pub(in crate::host::equivalence) fn wire_window_sync_on_tab_removed_from_essentials(
    spec: &TraceSpec,
) -> Verdict {
    let event = f_u64(&spec.call, "event");
    let move_result = spec.call["on_tab_move_result"].clone();
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = on_tab_removed_from_essentials(event, {
        let l = legs.clone();
        move |ev: u64| -> Value {
            l.borrow_mut().push(format!("on_tab_move:{ev}"));
            move_result
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2160 on_TabGroupMoved wiring — `return this.on_TabMove(aEvent);`
/// — a PURE pass-through: the single on_tab_move leg + the result
/// FLOWS BACK unchanged. NO flags at this level (the MOVE flag
/// appears only downstream, inside the on_tab_move leg).
pub(in crate::host::equivalence) fn wire_window_sync_on_tab_group_moved(
    spec: &TraceSpec,
) -> Verdict {
    let event = f_u64(&spec.call, "event");
    let move_result = spec.call["on_tab_move_result"].clone();
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = on_tab_group_moved(event, {
        let l = legs.clone();
        move |ev: u64| -> Value {
            l.borrow_mut().push(format!("on_tab_move:{ev}"));
            move_result
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2161 on_TabGroupUpdate wiring — the COMBINED flag
/// SYNC_FLAG_ICON | SYNC_FLAG_LABEL = 3 VERBATIM (computed from the
/// constants IN the port) + the delegate leg. The JS return of the
/// void delegate is a semantic no-op — the port returns ().
pub(in crate::host::equivalence) fn wire_window_sync_on_tab_group_update(
    spec: &TraceSpec,
) -> Verdict {
    let event = f_u64(&spec.call, "event");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    on_tab_group_update(event, {
        let l = legs.clone();
        move |ev: u64, flag: u32| {
            l.borrow_mut()
                .push(format!("delegate_generic_sync_event:{ev}:{flag}"));
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2162 on_TabUngrouped wiring — the JS comment block (no sync
/// needed — on_TabMove takes care of the position; the event still
/// fires for other components such as live folders) + return
/// Promise.resolve() — NOTHING else runs. The JS signature takes NO
/// aEvent parameter (the port carries no event handle either).
pub(in crate::host::equivalence) fn wire_window_sync_on_tab_ungrouped(spec: &TraceSpec) -> Verdict {
    let resolve_value = spec.call["resolve_value"].clone();
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = on_tab_ungrouped({
        let l = legs.clone();
        move || -> Value {
            l.borrow_mut().push("resolve".to_string());
            resolve_value
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
