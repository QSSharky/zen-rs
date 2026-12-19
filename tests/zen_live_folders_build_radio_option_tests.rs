// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B355 (2026-12-19): backs queue Q1888 _buildRadioOption —
// original src/zen/live-folders/providers/RssLiveFolder.sys.mjs:109.
// Ground truth: probe b355_probe.js 52/52 (pins R1-R10). The
// sibling builders (Q1889/Q1891) are name-only (the B348 lesson).
#![forbid(unsafe_code)]

use rewritten_rust::zen::live_folders::{build_radio_option, RadioOption};
use std::collections::BTreeMap;

fn args(limit: i64) -> Option<BTreeMap<String, i64>> {
    Some(BTreeMap::from([("limit".to_string(), limit)]))
}

fn radio(key: &str, value: i64, state: Option<i64>) -> RadioOption {
    build_radio_option(key, value, "id", args(value), state)
}

#[test]
fn unit_record_shape() {
    // R1 — the record shape: all six fields.
    let opt = build_radio_option("maxItems", 5, "id", args(5), Some(5));
    assert_eq!(opt.type_, "radio");
    assert_eq!(opt.key, "maxItems");
    assert_eq!(opt.value, 5);
    assert_eq!(opt.l10n_id, "id");
    assert_eq!(opt.l10n_args, args(5));
    assert!(opt.checked);
}

#[test]
fn behavioral_type_verbatim() {
    // R2 — the type leg VERBATIM "radio" (the port-owned literal).
    assert_eq!(radio("k", 1, Some(99)).type_, "radio");
}

#[test]
fn unit_checked_strict_true() {
    // R3 — checked: Some(5) === 5 → true (the strict equality).
    assert!(radio("k", 5, Some(5)).checked);
}

#[test]
fn edge_checked_none_false() {
    // R4 — checked: None === 5 → false (the undefined leg).
    assert!(!radio("k", 5, None).checked);
}

#[test]
fn edge_checked_zero_true() {
    // R5 — checked: Some(0) === 0 → true (the STRICT === edge:
    // 0 is NOT coerced away — unlike a falsy check).
    assert!(radio("k", 0, Some(0)).checked);
}

#[test]
fn behavioral_args_some_passthrough() {
    // R6 — l10n_args SOME passes through verbatim.
    assert_eq!(radio("k", 1, Some(1)).l10n_args, args(1));
}

#[test]
fn edge_args_none() {
    // R7 — l10n_args NONE (the all-time entry shape): the field
    // is absent (None).
    let opt = build_radio_option("k", 0, "id", None, Some(0));
    assert_eq!(opt.l10n_args, None);
    assert!(opt.checked);
}

#[test]
fn behavioral_key_verbatim() {
    // R8 — the key travels VERBATIM.
    assert_eq!(radio("timeRange", 0, Some(0)).key, "timeRange");
}

#[test]
fn purity_deterministic() {
    // R9 — identical inputs, identical records (x2).
    assert_eq!(radio("k", 7, Some(7)), radio("k", 7, Some(7)));
}

#[test]
fn edge_checked_mismatch_false() {
    // R10 — the mismatch: Some(5) vs value 6 → false (the === is
    // VALUE-equality, not presence).
    assert!(!radio("k", 6, Some(5)).checked);
}
