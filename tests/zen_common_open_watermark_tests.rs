// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B250 (2026-12-27): backs queue Q0771 openWatermark --
// original src/zen/common/modules/ZenStartup.mjs:145 (method
// body :145-155). Ground truth: probe b250_probe.js 7/7 (this
// file backs pins P1.1-P1.7). Size 11 <= 20 -- the GOAL
// section 3 floor-7 set stands alone (the body has NO
// switch/match; the per-branch rule for size > 20 does not
// apply). The pins fold 1:1 (the gate-true query + per-element
// writes, the gate-false early remove, the VERBATIM selector
// composition, the empty-match zero-write edge, the VERBATIM
// opacity value, the handle order, the once-per-call purity).
// State: RefCell (the seam-call log is the ONLY witness -- the
// B246 t4 precedent). The seam closures are BUILT INSIDE
// run_port and consumed by the call (the B248/B249 run_port
// pattern -- a helper RETURNING impl FnOnce over a &RefCell
// capture fires E0700 hidden-lifetime-capture under edition
// 2021).
#![forbid(unsafe_code)]
use rewritten_rust::zen::common::open_watermark;
use std::cell::RefCell;

struct Witness {
    removed_attrs: Vec<&'static str>,
    queries: Vec<String>,
    opacity_writes: Vec<(u64, f64)>,
}

impl Witness {
    fn new() -> RefCell<Witness> {
        RefCell::new(Witness {
            removed_attrs: Vec::new(),
            queries: Vec::new(),
            opacity_writes: Vec::new(),
        })
    }
}

/// Runs the port once against a shared witness; ALL THREE seam
/// closures are BUILT HERE and consumed by the call (the
/// B248/B249 run_port pattern -- a helper RETURNING impl FnOnce
/// over a &RefCell capture fires E0700 hidden-lifetime-capture
/// under edition 2021). The `elements` vector rides INTO the
/// query closure (move) and is cloned per call.
fn run_port(w: &RefCell<Witness>, gate: bool, elements: Vec<u64>) {
    let remove_seam = |name: &'static str| {
        w.borrow_mut().removed_attrs.push(name);
    };
    let query_seam = move |sel: &str| {
        w.borrow_mut().queries.push(sel.to_string());
        elements.clone()
    };
    let opacity_seam = |elem: u64, value: f64| {
        w.borrow_mut().opacity_writes.push((elem, value));
    };
    open_watermark(gate, remove_seam, query_seam, opacity_seam);
}

#[test]
fn t1_gate_true_queries_and_writes_each_element() {
    // P1.1: gate true + two matched elements -> ONE query with
    // the VERBATIM selector; ONE opacity write per element in
    // order; NO removeAttribute (the false-branch side effect
    // stays unreachable).
    let w = Witness::new();
    run_port(&w, true, vec![7, 9]);
    let log = w.borrow();
    assert!(log.removed_attrs.is_empty());
    assert_eq!(log.queries.len(), 1);
    assert_eq!(
        log.queries[0],
        "#browser > *:not(#zen-toast-container, #zen-browser-background), #urlbar"
    );
    assert_eq!(log.opacity_writes, vec![(7, 0.0), (9, 0.0)]);
}

#[test]
fn t2_gate_false_removes_and_returns_early() {
    // P1.2: gate false -> removeAttribute("zen-before-loaded")
    // EXACTLY ONCE (VERBATIM) and EARLY RETURN: no query, no
    // opacity writes.
    let w = Witness::new();
    run_port(&w, false, vec![7, 9]);
    let log = w.borrow();
    assert_eq!(log.removed_attrs, vec!["zen-before-loaded"]);
    assert!(log.queries.is_empty());
    assert!(log.opacity_writes.is_empty());
}

#[test]
fn t3_selector_composition_verbatim() {
    // P1.3: the selector is composed PORT-SIDE from the
    // VERBATIM literals -- the ":15" ignore list IN LIST ORDER
    // (zen-toast-container BEFORE zen-browser-background), the
    // "#browser > *:not(" prefix, the "), #urlbar" suffix
    // (structural pin on top of the t1 exact match).
    let w = Witness::new();
    run_port(&w, true, vec![]);
    let log = w.borrow();
    let sel = &log.queries[0];
    assert!(sel.starts_with("#browser > *:not("));
    assert!(sel.contains("#zen-toast-container, #zen-browser-background"));
    assert!(sel.ends_with("), #urlbar"));
}

#[test]
fn t4_empty_match_zero_writes() {
    // P1.4: zero matched elements -> the query STILL fires (the
    // selector is composed and queried unconditionally on the
    // true branch) but ZERO opacity writes (empty loop).
    let w = Witness::new();
    run_port(&w, true, vec![]);
    let log = w.borrow();
    assert_eq!(log.queries.len(), 1);
    assert!(log.opacity_writes.is_empty());
}

#[test]
fn t5_opacity_value_verbatim_zero() {
    // P1.5: EVERY opacity write carries the VERBATIM value 0
    // (JS :153 -- elem.style.opacity = 0; the repo opacity
    // convention is f64 -- download_animation.rs:204).
    let w = Witness::new();
    run_port(&w, true, vec![1, 2, 3]);
    let log = w.borrow();
    assert_eq!(log.opacity_writes.len(), 3);
    assert!(log.opacity_writes.iter().all(|(_, v)| *v == 0.0));
}

#[test]
fn t6_handle_order_preserved() {
    // P1.6: the iteration preserves the query order and the
    // handles EXACTLY ([7, 3, 9] -> writes (7, ..), (3, ..),
    // (9, ..)).
    let w = Witness::new();
    run_port(&w, true, vec![7, 3, 9]);
    let log = w.borrow();
    let handles: Vec<u64> = log.opacity_writes.iter().map(|(h, _)| *h).collect();
    assert_eq!(handles, vec![7, 3, 9]);
}

#[test]
fn t7_seams_fire_once_per_call_no_hidden_state() {
    // P1.7: independent calls -- gate true twice -> the query
    // fires EXACTLY twice (same selector each time); gate false
    // twice -> removeAttribute fires EXACTLY twice. No hidden
    // state between calls (FnOnce/FnMut semantics).
    let w = Witness::new();
    run_port(&w, true, vec![5]);
    run_port(&w, true, vec![5]);
    run_port(&w, false, vec![]);
    run_port(&w, false, vec![]);
    let log = w.borrow();
    assert_eq!(log.queries.len(), 2);
    assert_eq!(log.removed_attrs.len(), 2);
    assert_eq!(log.opacity_writes.len(), 2);
}
