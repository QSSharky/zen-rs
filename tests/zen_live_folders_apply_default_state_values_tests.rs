// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B331 (2026-12-19): backs queue Q1857 applyDefaultStateValues —
// original ZenLiveFoldersManager.sys.mjs:564. Ground truth: probe
// b331_probe.js 30/30 (cases A1-A11).
#![forbid(unsafe_code)]

use rewritten_rust::zen::live_folders::{apply_default_state_values, FolderStateValues};

fn empty() -> FolderStateValues {
    FolderStateValues::default()
}

// A1: empty state → all three defaults (interval 1800000 VERBATIM,
// lastFetched 0, options empty map).
#[test]
fn apply_defaults_empty_state() {
    let mut s = empty();
    apply_default_state_values(&mut s);
    assert_eq!(s.interval, Some(1_800_000)); // 30*60*1000 (:21 VERBATIM)
    assert_eq!(s.last_fetched, Some(0));
    assert_eq!(s.options, Some(Default::default()));
}

// A2: interval=0 → REPLACED (0 is FALSY — ||= is NOT ??=).
#[test]
fn apply_defaults_zero_interval_replaced() {
    let mut s = empty();
    s.interval = Some(0);
    apply_default_state_values(&mut s);
    assert_eq!(s.interval, Some(1_800_000));
}

// A3: interval truthy → kept.
#[test]
fn apply_defaults_truthy_interval_kept() {
    let mut s = empty();
    s.interval = Some(5000);
    apply_default_state_values(&mut s);
    assert_eq!(s.interval, Some(5000));
}

// A4: lastFetched=0 → stays 0 (||=0 value-wise no-op).
#[test]
fn apply_defaults_zero_last_fetched_stays() {
    let mut s = empty();
    s.last_fetched = Some(0);
    apply_default_state_values(&mut s);
    assert_eq!(s.last_fetched, Some(0));
}

// A5: lastFetched missing → 0.
#[test]
fn apply_defaults_missing_last_fetched_filled() {
    let mut s = empty();
    apply_default_state_values(&mut s);
    assert_eq!(s.last_fetched, Some(0));
}

// A6: options = Some(empty map) — an empty JS object is TRUTHY —
// KEPT (the port replaces only None).
#[test]
fn apply_defaults_empty_options_kept() {
    let mut s = empty();
    s.options = Some(Default::default());
    let before = s.options.clone();
    apply_default_state_values(&mut s);
    assert_eq!(s.options, before); // kept (not a fresh replacement)
}

// A7: options missing → fresh empty map.
#[test]
fn apply_defaults_missing_options_filled() {
    let mut s = empty();
    apply_default_state_values(&mut s);
    assert_eq!(s.options, Some(Default::default()));
}

// A8: interval=null mirror — None replaces (JS null is falsy).
#[test]
fn apply_defaults_null_interval_replaced() {
    let mut s = empty();
    s.interval = None; // JS null (falsy)
    apply_default_state_values(&mut s);
    assert_eq!(s.interval, Some(1_800_000));
}

// A9: in-place mutation — the caller's carrier IS the mutated one
// (&mut mirror of the JS identity return: same object, mutated keys).
#[test]
fn apply_defaults_in_place_identity() {
    let mut st = FolderStateValues {
        interval: Some(7),
        ..Default::default()
    };
    apply_default_state_values(&mut st);
    // the same binding holds the mutated state (foreign value kept,
    // defaults applied) — the JS `return state` is the &mut itself.
    assert_eq!(st.interval, Some(7));
    assert_eq!(st.last_fetched, Some(0));
    assert_eq!(st.options, Some(Default::default()));
}

// A10: duck-typing domain — foreign keys are host-side; the three
// managed keys are the port's whole domain (the :297 caller's
// {url, type} ride host-side — documented).
#[test]
fn apply_defaults_domain_is_three_keys() {
    let mut s = empty();
    // the carrier structurally holds ONLY the three keys.
    s.interval = Some(1);
    s.last_fetched = Some(2);
    s.options = Some([("k".to_string(), "v".to_string())].into_iter().collect());
    apply_default_state_values(&mut s);
    // all three truthy → nothing replaced.
    assert_eq!(s.interval, Some(1));
    assert_eq!(s.last_fetched, Some(2));
    assert_eq!(
        s.options
            .as_ref()
            .and_then(|m| m.get("k"))
            .map(String::as_str),
        Some("v")
    );
}

// A11: DEFAULT_FETCH_INTERVAL constant is the VERBATIM :21 value.
#[test]
fn apply_defaults_interval_constant_verbatim() {
    assert_eq!(
        rewritten_rust::zen::live_folders::DEFAULT_FETCH_INTERVAL,
        30 * 60 * 1000
    );
    let mut s = empty();
    apply_default_state_values(&mut s);
    assert_eq!(
        s.interval,
        Some(rewritten_rust::zen::live_folders::DEFAULT_FETCH_INTERVAL)
    );
}
