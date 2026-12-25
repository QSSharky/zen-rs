// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The wiring bodies of the equivalence engine — the per-port seam
//! decompositions live in the FAMILY modules (`folders`,
//! `library`, `library_sections`, `spaces` — ONE file per family,
//! the review-27 watch plan); this module keeps the shared delta
//! machinery (the compare helpers + the merge + the verdict
//! collapse), the canonical f_* trace-fact readers, and the
//! `registry` submodule (the dispatch over the trace `port` field).

mod about;
mod boosts_editor;
mod boosts_manager;
mod child_ops;
mod common_utils;
mod compact_mode;
mod content_handler_child;
mod content_handler_parent;
mod download_animation;
mod emoji_ops;
mod essentials_promo;
mod folders;
mod github_provider;
mod glance;
mod initialized_promise;
mod library;
mod library_sections;
mod little_window;
mod live_folder;
mod media_controller;
mod migration_utils;
mod mods_marketplace;
mod parent_ops;
mod pgo_training;
mod pinned_tab_manager;
mod profile_migrators;
mod progress_bar;
mod registry;
mod routing;
mod rss_provider;
mod search;
mod selector_ops;
mod session_manager;
mod settings_primitives;
mod settings_shortcuts;
mod share_client;
mod share_dialog;
mod share_manager;
mod space_creation;
mod space_element;
mod spaces;
mod spaces_swipe;
mod split_view;
mod startup_delegates;
mod sync;
mod sync_applier;
mod sync_ops;
mod theme_modifier;
mod toasts;
mod tokens;
mod ui_component;
mod ui_manager;
mod ui_migration;
mod urlbar;
mod vertical_tabs;
mod welcome;
mod widget;
mod window_drag_child;
mod window_drag_parent;
mod window_sync;
mod zap_bar;
mod zap_dissolve;
mod zap_overlay;
mod zen_drag_and_drop;
mod zen_folder;
mod zen_kbs;
mod zen_live_folders;
mod zen_mods;
mod zen_settings;

pub(super) use super::{FieldFinal, TraceSpec, Verdict, WorkspaceFact};

pub use registry::run_spec;

use serde_json::Value;

/// The result comparison — None on equality, the delta string
/// otherwise (the JSON values compare structurally).
fn compare_result(expected: &Value, actual: Value) -> Option<String> {
    if actual == *expected {
        None
    } else {
        Some(format!("result: expected {expected} got {actual}"))
    }
}

/// The seam-read comparison — None on equality (or when the
/// scenario does not carry the reads observable), the delta
/// string otherwise.
fn compare_reads(expected: Option<&Vec<u64>>, actual: &[u64]) -> Option<String> {
    match expected {
        None => None,
        Some(exp) if exp == actual => None,
        Some(exp) => Some(format!("reads: expected {exp:?} got {actual:?}")),
    }
}

/// The leg-sequence comparison — None on equality (or when the
/// scenario does not carry the legs observable), the delta string
/// otherwise (the route-form family observable — INTEGRATION-42).
fn compare_legs(expected: Option<&Vec<String>>, actual: &[String]) -> Option<String> {
    match expected {
        None => None,
        Some(exp) if exp == actual => None,
        Some(exp) => Some(format!("legs: expected {exp:?} got {actual:?}")),
    }
}

/// The removal-pair comparison — None on equality (or when the
/// scenario does not carry the pairs observable), the delta
/// string otherwise.
fn compare_pairs(
    expected: Option<&Vec<(u64, String)>>,
    actual: &[(u64, String)],
) -> Option<String> {
    match expected {
        None => None,
        Some(exp) if exp == actual => None,
        Some(exp) => Some(format!("pairs: expected {exp:?} got {actual:?}")),
    }
}

/// The attribute-set comparison — None on equality (or when the
/// scenario does not carry the sets observable), the delta
/// string otherwise.
fn compare_sets(
    expected: Option<&Vec<(u64, String, String)>>,
    actual: &[(u64, String, String)],
) -> Option<String> {
    match expected {
        None => None,
        Some(exp) if exp == actual => None,
        Some(exp) => Some(format!("sets: expected {exp:?} got {actual:?}")),
    }
}

/// The deltas joined into ONE divergence detail (None when BOTH
/// observables match — the empty parts are filtered, the join
/// never leads with a separator).
fn merge_details(parts: Vec<Option<String>>) -> Option<String> {
    let parts: Vec<String> = parts.into_iter().flatten().collect();
    if parts.is_empty() {
        None
    } else {
        Some(parts.join("; "))
    }
}

/// The detail-to-verdict collapse — None = MATCH; Some = the
/// RECORDED divergence (the engine never fails the run). The
/// wiring tails share this ONE shape.
fn verdict(detail: Option<String>) -> Verdict {
    match detail {
        None => Verdict::Match,
        Some(d) => Verdict::Divergence { detail: d },
    }
}

/// The f64-to-JSON normalization — integral floats take the
/// INTEGER lexical form: the browser records `JSON.stringify(1)`
/// as `1` (the JS never writes the `.0` tail), while serde_json
/// serializes `1.0_f64` as `1.0` — and serde_json's Value
/// equality is lexical (int-vs-float). The normalization aligns
/// the Rust serialization with the JS record — the JSON number
/// is the SAME number (the lexing is a serialization convention,
/// NOT a value difference). The NaN/Infinity legs stay
/// unrepresentable (the trace format carries no NaN — the
/// format_time precedent).
fn json_f64(x: f64) -> Value {
    if x.is_finite() && x.fract() == 0.0 && x.abs() <= 9.2e18 {
        Value::from(x as i64)
    } else {
        Value::from(x)
    }
}

/// The f64-array normalization (the json_f64 element-wise — the
/// blend/composite channel arrays).
fn json_f64_array(a: [f64; 3]) -> Value {
    Value::Array(a.map(json_f64).to_vec())
}

// ================================================================
// The canonical trace-fact readers (the house f_* set)
// ================================================================
//
// ONE definition per reader — every wiring module imports the name
// it rides (the call sites keep the bare `f_str(call, "key")` shape;
// the module-private duplicates are gone). The expect boundary is
// the house domain: a missing or mis-typed fact is an authoring bug
// — the expect message names the fact, the backtrace names the
// key's call site (the lib discipline: expect-with-msg, never a
// bare panic).

/// The string-fact read (the call key → the owned String).
fn f_str(call: &Value, key: &str) -> String {
    call[key]
        .as_str()
        .expect("the trace carries the string fact")
        .to_string()
}

/// The string-fact read from a bare value (the nested-fact form —
/// the carrier already rode the parse).
fn f_str_raw(v: &Value) -> String {
    v.as_str()
        .expect("the trace carries the string fact")
        .to_string()
}

/// The bool-fact read.
fn f_bool(call: &Value, key: &str) -> bool {
    call[key]
        .as_bool()
        .expect("the trace carries the bool fact")
}

/// The u64-fact read (the handle domain).
fn f_u64(call: &Value, key: &str) -> u64 {
    call[key].as_u64().expect("the trace carries the u64 fact")
}

/// The i64-fact read.
fn f_i64(call: &Value, key: &str) -> i64 {
    call[key].as_i64().expect("the trace carries the i64 fact")
}

/// The f64-fact read.
fn f_f64(call: &Value, key: &str) -> f64 {
    call[key].as_f64().expect("the trace carries the f64 fact")
}

/// The f64-fact read from a bare value (the array-element form —
/// the carrier already rode the parse).
fn f_f64_raw(v: &Value) -> f64 {
    v.as_f64().expect("the trace carries the f64 fact")
}

/// The string-array read (the serde form — the element shapes ride
/// the deserializer).
fn f_str_array(call: &Value, key: &str) -> Vec<String> {
    serde_json::from_value(call[key].clone()).expect("the trace carries the string array")
}

/// The u64-array read (the serde form — the handle-array domain:
/// the selection / query-answer / pages / engines shapes).
fn f_u64_array(call: &Value, key: &str) -> Vec<u64> {
    serde_json::from_value(call[key].clone()).expect("the trace carries the u64 array")
}

/// The optional string read (null OR absent -> None).
fn f_opt_str(call: &Value, key: &str) -> Option<String> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_str()
                .expect("the trace carries the optional string")
                .to_string(),
        ),
    }
}

/// The optional u64 read (null OR absent -> None).
fn f_opt_u64(call: &Value, key: &str) -> Option<u64> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(v.as_u64().expect("the trace carries the optional u64")),
    }
}

/// The optional f64 read (null OR absent -> None — the port-side
/// default rides the None).
fn f_opt_f64(call: &Value, key: &str) -> Option<f64> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(v.as_f64().expect("the trace carries the optional f64")),
    }
}

/// The optional bool read (null OR absent -> None).
fn f_opt_bool(call: &Value, key: &str) -> Option<bool> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(v.as_bool().expect("the trace carries the optional bool")),
    }
}

/// The optional string-array read (null OR absent -> None; the
/// serde form for the element shapes).
fn f_opt_str_array(call: &Value, key: &str) -> Option<Vec<String>> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            serde_json::from_value(v.clone()).expect("the trace carries the optional string array"),
        ),
    }
}

/// The string-array read with the EMPTY-allowed form (null OR
/// absent -> the empty vec — the dismissed / names / present
/// domains; the *_or_empty convention).
fn f_str_array_or_empty(call: &Value, key: &str) -> Vec<String> {
    match call.get(key) {
        None | Some(Value::Null) => Vec::new(),
        Some(v) => serde_json::from_value(v.clone()).expect("the trace carries the string array"),
    }
}
