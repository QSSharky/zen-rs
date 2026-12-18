// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `async getChangedIDs()` —
// `src/zen/sync/ZenSpacesSync.sys.mjs:154` (Q2912 — size 3 —
// ASYNC): ONE delegation leg — the model result flows VERBATIM
// through the port (the body carries NO await — the async Promise
// wrapper is host-side; B224 sync-port convention). Citation:
// ZenSpacesSync.sys.mjs:154 — the queue row Q2912 (own line, exact,
// no range). NAME-COLLISION NOTE: Q2591 (ZenSpaceBookmarksStorage
// .js:216) shares the canonical get_changed_ids — a DIFFERENT body
// (DB query + row loop); this binary pins the :154 delegation.
// Pins from probe b231_probe.js P2 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::sync::get_changed_ids;
use std::cell::RefCell;
use std::collections::HashMap;

fn run_gci(
    order: &RefCell<Vec<String>>,
    model_result: HashMap<String, u64>,
) -> HashMap<String, u64> {
    get_changed_ids(|| {
        order.borrow_mut().push("computeChangedIDs".to_string());
        model_result
    })
}

fn reference_gci(
    order: &RefCell<Vec<String>>,
    model_result: HashMap<String, u64>,
) -> HashMap<String, u64> {
    // Independent test reference for the original delegation
    // `async getChangedIDs() { return ZenSpacesSyncModel
    // .computeChangedIDs(); }` (ZenSpacesSync.sys.mjs:154): ONE
    // leg; the result flows verbatim.
    order.borrow_mut().push("computeChangedIDs".to_string());
    model_result
}

#[test]
fn unit_reference_delegation() {
    // The port answer equals the independent reference (the same
    // leg + the same flowed result).
    let port_order = RefCell::new(Vec::new());
    let ref_order = RefCell::new(Vec::new());
    let mut result = HashMap::new();
    result.insert("id1".to_string(), 11u64);
    let port = run_gci(&port_order, result.clone());
    let reference = reference_gci(&ref_order, result);
    assert_eq!(*port_order.borrow(), *ref_order.borrow());
    assert_eq!(port, reference);
}

#[test]
fn order_exact_sequence() {
    // ONE leg in the EXACT position: the seam runs exactly once
    // (the probe P2 leg-count witness).
    let order = RefCell::new(Vec::new());
    let mut result = HashMap::new();
    result.insert("only".to_string(), 1u64);
    run_gci(&order, result);
    assert_eq!(*order.borrow(), vec!["computeChangedIDs".to_string()]);
}

#[test]
fn result_flows_verbatim() {
    // The model result flows VERBATIM (identity of entries — not a
    // rebuild): three entries with distinct values.
    let order = RefCell::new(Vec::new());
    let mut result = HashMap::new();
    result.insert("a".to_string(), 10u64);
    result.insert("b".to_string(), 20u64);
    result.insert("c".to_string(), 30u64);
    let out = run_gci(&order, result.clone());
    assert_eq!(out.len(), 3);
    assert_eq!(out.get("a"), Some(&10));
    assert_eq!(out.get("b"), Some(&20));
    assert_eq!(out.get("c"), Some(&30));
    assert_eq!(out, result);
}

#[test]
fn empty_result_flows() {
    // An EMPTY result flows too (NO guard in the JS body — the
    // probe P2 empty witness): 1 leg, empty map out.
    let order = RefCell::new(Vec::new());
    let out = run_gci(&order, HashMap::new());
    assert_eq!(*order.borrow(), vec!["computeChangedIDs".to_string()]);
    assert!(out.is_empty());
}

#[test]
fn literal_leg_counts() {
    // The count: ALWAYS exactly 1 leg (the delegation shape — no
    // branches in this port).
    let order = RefCell::new(Vec::new());
    let mut result = HashMap::new();
    result.insert("x".to_string(), 7u64);
    run_gci(&order, result);
    assert_eq!(order.borrow().len(), 1);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — ALWAYS 1 leg; the result stable (no
    // drift; the probe purity loop).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        let mut result = HashMap::new();
        result.insert(format!("id{i}"), i);
        let out = run_gci(&order, result.clone());
        assert_eq!(order.borrow().len(), 1, "iteration {i}");
        assert_eq!(out, result, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX values + long keys + MANY entries flow verbatim
    // (the delegation carries everything — no truncation).
    let order = RefCell::new(Vec::new());
    let mut result = HashMap::new();
    result.insert("max".to_string(), u64::MAX);
    result.insert("k".repeat(4096), 0);
    for i in 0..1000u64 {
        result.insert(format!("e{i}"), i);
    }
    let out = run_gci(&order, result.clone());
    assert_eq!(order.borrow().len(), 1);
    assert_eq!(out.get("max"), Some(&u64::MAX));
    assert_eq!(out.len(), result.len());
    assert_eq!(out, result);
}
