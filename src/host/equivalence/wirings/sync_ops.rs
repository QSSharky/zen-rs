// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The SYNC-OPS family wirings — slice 8 of the
//! ZenSpacesSync engine-ops cluster (ZenSpacesSync.sys.mjs
//! :42-181 — the store/tracker/engine override classes; the
//! Rust ports live in engine_ops.rs / tracker_ops.rs /
//! store_ops.rs). The 14 wire-ports: the VERBATIM constants
//! (version / syncPriority / allowSkippedRecord), the
//! class-handle passthroughs (_storeObj / _trackerObj /
//! _recordObj — the host-conducted opaque u64 model), the
//! tracker accessors (ignoreAll getter/setter), the
//! reconcile set algebra, the disposition enums (Debug
//! form — RECORDED), the seam delegates (getChangedIDs /
//! _onRecordsWritten — the recorder closures; the model
//! deadlock port is NOT called) and the observer (observe —
//! the 8-argument seam fan-out with the RefCell legs). The
//! mod.rs async store stubs (Q2895-Q2899) are DEFERRED
//! (no async precedent in the harness; the stub bodies
//! diverge from the faithful JS — RECORDED); onStart /
//! onStop (Q2903/Q2904) have NO Rust port (Services.obs
//! host-extract — the absence recorded).

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::sync::tracker_ops::observe;
use crate::zen::sync::{
    allow_skipped_record, change_item_id, get_changed_ids, ignore_all, on_records_written,
    reconcile, record_obj, set_ignore_all, store_obj, sync_priority, track_remaining_changes,
    tracker_obj, version,
};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

/// The Q2909 version wiring — the VERBATIM constant 3 rides
/// through the port unchanged. PURE — the zero-leg form.
pub(in crate::host::equivalence) fn wire_sync_ops_version(spec: &TraceSpec) -> Verdict {
    let answer = version();
    let actual = serde_json::to_value(answer).expect("the version constant serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2910 syncPriority wiring — the VERBATIM constant 8.
/// PURE — the zero-leg form.
pub(in crate::host::equivalence) fn wire_sync_ops_sync_priority(spec: &TraceSpec) -> Verdict {
    let answer = sync_priority();
    let actual = serde_json::to_value(answer).expect("the sync_priority constant serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2911 allowSkippedRecord wiring — the VERBATIM
/// constant true. PURE — the zero-leg form.
pub(in crate::host::equivalence) fn wire_sync_ops_allow_skipped_record(
    spec: &TraceSpec,
) -> Verdict {
    let answer = allow_skipped_record();
    let actual = serde_json::to_value(answer).expect("the allow flag serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2906 _storeObj wiring — the class handle rides back
/// (the host-conducted opaque u64 model; the port fabricates
/// NO class value). PURE — the zero-leg form.
pub(in crate::host::equivalence) fn wire_sync_ops_store_obj(spec: &TraceSpec) -> Verdict {
    let handle: u64 = serde_json::from_value(spec.call["handle"].clone())
        .expect("the store_obj trace carries the handle");
    let answer = store_obj(handle);
    let actual = serde_json::to_value(answer).expect("the handle serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2907 _trackerObj wiring — the same class-reference
/// contract. PURE — the zero-leg form.
pub(in crate::host::equivalence) fn wire_sync_ops_tracker_obj(spec: &TraceSpec) -> Verdict {
    let handle: u64 = serde_json::from_value(spec.call["handle"].clone())
        .expect("the tracker_obj trace carries the handle");
    let answer = tracker_obj(handle);
    let actual = serde_json::to_value(answer).expect("the handle serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2908 _recordObj wiring — the same class-reference
/// contract. PURE — the zero-leg form.
pub(in crate::host::equivalence) fn wire_sync_ops_record_obj(spec: &TraceSpec) -> Verdict {
    let handle: u64 = serde_json::from_value(spec.call["handle"].clone())
        .expect("the record_obj trace carries the handle");
    let answer = record_obj(handle);
    let actual = serde_json::to_value(answer).expect("the handle serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2901 ignoreAll getter wiring — the identity read of
/// the tracker's own flag (the class-field initial false).
/// PURE — the zero-leg form.
pub(in crate::host::equivalence) fn wire_sync_ops_ignore_all(spec: &TraceSpec) -> Verdict {
    let flag: bool = serde_json::from_value(spec.call["ignore_all"].clone())
        .expect("the ignore_all trace carries the flag");
    let answer = ignore_all(&flag);
    let actual = serde_json::to_value(answer).expect("the ignore_all read serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2902 ignoreAll setter wiring — VOID + the observable
/// mutation leg (the wire reads the field back; the class
/// initial false mirrors the JS :83).
pub(in crate::host::equivalence) fn wire_sync_ops_set_ignore_all(spec: &TraceSpec) -> Verdict {
    let value: bool = serde_json::from_value(spec.call["value"].clone())
        .expect("the set_ignore_all trace carries the value");
    let mut flag = false;
    set_ignore_all(&mut flag, value);
    let legs = vec![format!("ignore_all:{flag}")];
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2900 changeItemID wiring — the empty override; the
/// disposition enum rides the Debug form (no serde derive —
/// the convention RECORDED).
pub(in crate::host::equivalence) fn wire_sync_ops_change_item_id(spec: &TraceSpec) -> Verdict {
    let id: String = serde_json::from_value(spec.call["id"].clone())
        .expect("the change_item_id trace carries the id");
    let new_id: String = serde_json::from_value(spec.call["new_id"].clone())
        .expect("the change_item_id trace carries the new_id");
    let disposition = change_item_id(&id, &new_id);
    let actual = serde_json::Value::String(format!("{disposition:?}"));
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2914 trackRemainingChanges wiring — the empty
/// override on the ENGINE class (the port comment names the
/// Tracker — the queue row :176 is the engine row; the empty
/// contract identical — recorded); the disposition Debug
/// form.
pub(in crate::host::equivalence) fn wire_sync_ops_track_remaining_changes(
    spec: &TraceSpec,
) -> Verdict {
    let disposition = track_remaining_changes();
    let actual = serde_json::Value::String(format!("{disposition:?}"));
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2913 _reconcile wiring — the set algebra + the
/// VERBATIM true verdict; the tuple rides the object form
/// {modified, verdict} with the set SORTED (the HashSet
/// serialization order is random — RECORDED). The
/// empty-string id is a REGULAR key (no falsy guard).
pub(in crate::host::equivalence) fn wire_sync_ops_reconcile(spec: &TraceSpec) -> Verdict {
    let modified: Vec<String> = serde_json::from_value(spec.call["modified"].clone())
        .expect("the reconcile trace carries the modified set");
    let item_id: String = serde_json::from_value(spec.call["item_id"].clone())
        .expect("the reconcile trace carries the item_id");
    let set: HashSet<String> = modified.iter().cloned().collect();
    let (new_set, verdict_flag) = reconcile(set, item_id);
    let mut sorted: Vec<String> = new_set.iter().cloned().collect();
    sorted.sort();
    let actual = serde_json::json!({"modified": sorted, "verdict": verdict_flag});
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2912 getChangedIDs wiring — ONE delegation leg; the
/// injected seam map flows verbatim (the model method NOT
/// called — the wire is lock-free). PURE — the zero-leg
/// form.
pub(in crate::host::equivalence) fn wire_sync_ops_get_changed_ids(spec: &TraceSpec) -> Verdict {
    let changed: HashMap<String, u64> = serde_json::from_value(spec.call["changed"].clone())
        .expect("the get_changed_ids trace carries the changed map");
    let answer = get_changed_ids(|| changed);
    let actual = serde_json::to_value(answer).expect("the changed map serializes");
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2915 _onRecordsWritten wiring — ONE delegation leg;
/// the recorder closure captures the succeeded array (the
/// model mark_uploaded method itself is the b97 deadlock
/// port and is NOT called — the seam is lock-free). VOID +
/// the recorded-argument leg.
pub(in crate::host::equivalence) fn wire_sync_ops_on_records_written(spec: &TraceSpec) -> Verdict {
    let succeeded: Vec<String> = serde_json::from_value(spec.call["succeeded"].clone())
        .expect("the on_records_written trace carries the succeeded list");
    let recorded = RefCell::new(Vec::<String>::new());
    on_records_written(succeeded, |ids| *recorded.borrow_mut() = ids);
    let legs = vec![format!("succeeded:{}", recorded.borrow().join(","))];
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2905 observe wiring — the 8-argument seam fan-out
/// with the RefCell legs (the invalidate count / the
/// sync_log / the log_error / the score). The subject
/// parameter is DEAD (never read — recorded); the
/// score_increment is the host-resolved external constant
/// (the cells inject the test value); the caught object
/// rides host-side (the message VERBATIM). VOID + the
/// legs.
pub(in crate::host::equivalence) fn wire_sync_ops_observe(spec: &TraceSpec) -> Verdict {
    let ignore_all_flag: bool = serde_json::from_value(spec.call["ignore_all"].clone())
        .expect("the observe trace carries the ignore_all flag");
    let topic: String = serde_json::from_value(spec.call["topic"].clone())
        .expect("the observe trace carries the topic");
    let score_start: f64 = serde_json::from_value(spec.call["score"].clone())
        .expect("the observe trace carries the score");
    let score_increment: f64 = serde_json::from_value(spec.call["score_increment"].clone())
        .expect("the observe trace carries the score_increment");
    let pending: String = serde_json::from_value(spec.call["pending"].clone())
        .expect("the observe trace carries the pending branch");
    let mut score = score_start;
    let invalidate_count = RefCell::new(0usize);
    let sync_logs = RefCell::new(Vec::<String>::new());
    let log_errors = RefCell::new(Vec::<String>::new());
    observe(
        ignore_all_flag,
        &topic,
        &mut score,
        score_increment,
        || *invalidate_count.borrow_mut() += 1,
        || match pending.as_str() {
            "ok-true" => Ok(true),
            "ok-false" => Ok(false),
            _ => Err(()),
        },
        |msg| sync_logs.borrow_mut().push(msg),
        |msg| log_errors.borrow_mut().push(msg),
    );
    let mut legs = vec![format!("invalidate:{}", *invalidate_count.borrow())];
    for msg in sync_logs.borrow().iter() {
        legs.push(format!("sync_log:{msg}"));
    }
    for msg in log_errors.borrow().iter() {
        legs.push(format!("log_error:{msg}"));
    }
    legs.push(format!("score:{score}"));
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}
