// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The TOASTS family wirings — INTEGRATION-189
//! (the FOUR DONE queue rows over the ONE port file
//! ZenToasts.mjs: toastContainer Q0776 :15-20 + hide Q0779
//! :72-80 + clearTimer Q0781 :101-107 + scheduleHide Q0782
//! :109-112 — toast_manager.rs :114 + :177 + :143 + :78; the
//! nsZenToastManager timer units, B034/B368).
//!
//! The timer map is the manager host state (the Map<string, number>
//! JSDoc :11-12) injected as the ToastTimeoutStore carrier —
//! NEVER fabricated; the timer ids and the hide closure are
//! opaque markers (the observed id type recorded from the JSDoc,
//! no id arithmetic observed at the positions). The GETTER cell
//! mirrors the caller-owned cache convention (the #container
//! field — null === None): the falsy check — the VERBATIM
//! getElementById("zen-toast-container") fetch — the cache
//! write-back — the return; QUIRK (recorded NOT fixed): the JS
//! falsy semantics — a null fetch result keeps the cache falsy
//! so the NEXT call retries (G3/G4). The CLEAR cell: the map get
//! — the if (timer) guard — the clearTimeout seam (VERBATIM
//! clearTimeout, the host timer FFI) — the per-key delete;
//! QUIRK (recorded NOT fixed): the JS truthy gate vs the opaque
//! TimerHandle (the setTimeout ids are >= 1 — presence ===
//! truthy, T4). The HIDE cell mirrors the chain by delegating
//! INTERNALLY to the clear_timer port (the B367 precedent — the
//! leg ORDER pin: the clear (:73) PRECEDES the find guard (:77)
//! and the hide leg (:78)); the DOM find is host-side (the
//! toast_found fact — the B365 DOM-legs-to-flags pattern) and
//! the hideToast seam stays Q0780 NOT_STARTED (the animation
//! leg — the closure-injection precedent). The SCHEDULE cell:
//! the clearTimer seam UNCONDITIONAL — set_timeout(hide,
//! timeout) — the map insert; the hide closure is host state
//! (built target-side in show() :40-46 — NOT modeled, NOT
//! fabricated); the DEFAULT timeout fixture rides the VERBATIM
//! DEFAULT_TOAST_TIMEOUT_MS = 2000 (:5). NO witness bin for
//! schedule_hide (the size-4 seam chain — the b153 precedent).
//! Witness: the THREE family bins zen_toasts_{hide,
//! clear_timer,toast_container}_tests (24 tests — the bins ARE
//! the contract table; the purity/idempotence/other-keys probes
//! stay witness-only).

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::common::{
    clear_timer, hide, schedule_hide, toast_container, TimerHandle, ToastHideCallback,
    ToastTimeoutStore,
};
use serde_json::Value;
use std::cell::RefCell;

/// The file-local string reader (the house f_* pattern).
fn f_str(call: &Value, key: &str) -> String {
    call[key]
        .as_str()
        .expect("the toasts trace carries the string field")
        .to_string()
}

/// The file-local bool reader (the house f_* pattern).
fn f_bool(call: &Value, key: &str) -> bool {
    call[key]
        .as_bool()
        .expect("the toasts trace carries the bool field")
}

/// The file-local numeric reader (the house f_* pattern).
fn f_f64(call: &Value, key: &str) -> f64 {
    call[key]
        .as_f64()
        .expect("the toasts trace carries the numeric field")
}

/// The file-local optional-u64 reader (null OR absent -> None —
/// the nullish cache / the nullish fetch answer; the house f_*
/// pattern).
fn f_opt_u64(call: &Value, key: &str) -> Option<u64> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(value) => Some(
            value
                .as_u64()
                .expect("the toasts trace carries the optional element id"),
        ),
    }
}

/// The store-keys render (the sorted key list — the TimerHandle
/// is an opaque marker, the KEY is the observable).
fn render_store(store: &ToastTimeoutStore) -> Value {
    let mut keys: Vec<String> = store.timeouts.keys().cloned().collect();
    keys.sort();
    serde_json::json!({
        "timeouts": keys,
    })
}

// ================================================================
// The getter cell (Q0776 — caller-owned cache)
// ================================================================

/// The Q0776 toast_container wiring — the falsy check — the
/// VERBATIM getElementById fetch — the cache write-back — the
/// return (:15-20). QUIRK (recorded NOT fixed): the null fetch
/// result keeps the cache falsy — the NEXT call retries (the
/// G3/G4 domain; the wire pins ONE call per trace).
pub(in crate::host::equivalence) fn wire_toasts_toast_container(spec: &TraceSpec) -> Verdict {
    let container = f_opt_u64(&spec.call, "container");
    let fetch_result = f_opt_u64(&spec.call, "fetch_result");
    let mut cache = container;
    let legs = RefCell::new(Vec::<String>::new());
    let out = toast_container(&mut cache, |id| {
        legs.borrow_mut().push(format!("get-element-by-id:{id}"));
        fetch_result
    });
    let observed = legs.borrow().clone();
    let result = match out {
        Some(id) => Value::Number(serde_json::Number::from(id)),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// ================================================================
// The timer cells (Q0781 clear / Q0779 hide / Q0782 schedule)
// ================================================================

/// The Q0781 clear_timer wiring — the map get — the guard — the
/// clearTimeout seam — the per-key delete (:101-107). QUIRK
/// (recorded NOT fixed): the JS truthy gate vs the opaque
/// TimerHandle (the ids are >= 1 — presence === truthy).
pub(in crate::host::equivalence) fn wire_toasts_clear_timer(spec: &TraceSpec) -> Verdict {
    let message_id = f_str(&spec.call, "message_id");
    let has_timer = f_bool(&spec.call, "has_timer");
    let mut store = ToastTimeoutStore::new();
    if has_timer {
        store.timeouts.insert(message_id.clone(), TimerHandle);
    }
    let legs = RefCell::new(Vec::<String>::new());
    clear_timer(&mut store, &message_id, |_timer| {
        legs.borrow_mut().push("clear-timeout".to_string());
    });
    let observed = legs.borrow().clone();
    let result = render_store(&store);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0779 hide wiring — the INTERNAL clear_timer delegation
/// (the B367 precedent — the leg ORDER pin: the clear (:73)
/// PRECEDES the hide (:78)) — the host-side find fact — the
/// guard — the hideToast seam (Q0780 NOT_STARTED — the
/// animation leg).
pub(in crate::host::equivalence) fn wire_toasts_hide(spec: &TraceSpec) -> Verdict {
    let message_id = f_str(&spec.call, "message_id");
    let has_timer = f_bool(&spec.call, "has_timer");
    let toast_found = f_bool(&spec.call, "toast_found");
    let mut store = ToastTimeoutStore::new();
    if has_timer {
        store.timeouts.insert(message_id.clone(), TimerHandle);
    }
    let legs = RefCell::new(Vec::<String>::new());
    hide(
        &mut store,
        &message_id,
        toast_found,
        |_timer| {
            legs.borrow_mut().push("clear-timeout".to_string());
        },
        || {
            legs.borrow_mut().push("hide-toast".to_string());
        },
    );
    let observed = legs.borrow().clone();
    let result = render_store(&store);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0782 schedule_hide wiring — the clearTimer seam
/// UNCONDITIONAL — set_timeout(hide, timeout) — the map insert
/// (:109-112). The hide closure is host state (the opaque
/// marker — built target-side in show(), NOT fabricated); the
/// leg renders the observed arguments (the message id + the
/// timeout ms). NO witness bin (the size-4 seam chain — the
/// b153 precedent).
pub(in crate::host::equivalence) fn wire_toasts_schedule_hide(spec: &TraceSpec) -> Verdict {
    let message_id = f_str(&spec.call, "message_id");
    let timeout_ms = f_f64(&spec.call, "timeout_ms");
    let mut store = ToastTimeoutStore::new();
    let legs = RefCell::new(Vec::<String>::new());
    schedule_hide(
        &mut store,
        &message_id,
        ToastHideCallback,
        timeout_ms,
        |id| {
            legs.borrow_mut().push(format!("clear-timer:{id}"));
        },
        |_hide, timeout| {
            legs.borrow_mut().push(format!("set-timeout:{timeout}"));
            TimerHandle
        },
    );
    let observed = legs.borrow().clone();
    let result = render_store(&store);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
