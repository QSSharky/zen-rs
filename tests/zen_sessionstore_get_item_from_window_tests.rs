// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getItemFromWindow(aWindow,
// aItemId)` — `src/zen/sessionstore/ZenWindowSync.sys.mjs:503`
// (Q2112 — size 6): the !aItemId FALSY guard + the
// getElementById leg. Citation: ZenWindowSync.sys.mjs:503 — the
// queue row Q2112 (own line, exact, no range). Pins from probe
// b238_probe.js P1 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::sessionstore::get_item_from_window;
use std::cell::RefCell;

fn run_gifw(
    order: &RefCell<Vec<String>>,
    window: u64,
    item_id: Option<&str>,
    elements: &[(&str, u64)],
) -> Option<u64> {
    get_item_from_window(window, item_id, |win, id| {
        order.borrow_mut().push(format!("getElement:{win}:{id}"));
        elements
            .iter()
            .find(|(known, _)| *known == id)
            .map(|(_, handle)| *handle)
    })
}

fn reference_gifw(
    order: &RefCell<Vec<String>>,
    window: u64,
    item_id: Option<&str>,
    elements: &[(&str, u64)],
) -> Option<u64> {
    // Independent test reference for the original body
    // (ZenWindowSync.sys.mjs:503-508): the falsy guard + the
    // lookup leg.
    match item_id {
        Some(id) if !id.is_empty() => {
            order.borrow_mut().push(format!("getElement:{window}:{id}"));
            elements
                .iter()
                .find(|(known, _)| *known == id)
                .map(|(_, handle)| *handle)
        }
        _ => None,
    }
}

#[test]
fn unit_reference_matrix() {
    // The port result + legs equal the independent reference.
    let elements = [("tab-1", 500u64), ("tab-2", 600)];
    let cases: [(u64, Option<&str>); 4] = [
        (7, Some("tab-1")),
        (7, Some("")),
        (7, None),
        (7, Some("tab-x")),
    ];
    for (window, item_id) in cases {
        let port = RefCell::new(Vec::new());
        let reference = RefCell::new(Vec::new());
        let p = run_gifw(&port, window, item_id, &elements);
        let r = reference_gifw(&reference, window, item_id, &elements);
        assert_eq!(p, r);
        assert_eq!(*port.borrow(), *reference.borrow());
    }
}

#[test]
fn falsy_guard_empty_string() {
    // The «» id — JS falsy → None with ZERO legs (the guard
    // short-circuits; probe P1 empty witness).
    let order = RefCell::new(Vec::new());
    let out = run_gifw(&order, 7, Some(""), &[("tab-1", 500)]);
    assert_eq!(out, None);
    assert_eq!(order.borrow().len(), 0);
}

#[test]
fn falsy_guard_null() {
    // The None id (JS null/undefined) — falsy → None with ZERO
    // legs (probe P1 null witness).
    let order = RefCell::new(Vec::new());
    let out = run_gifw(&order, 7, None, &[("tab-1", 500)]);
    assert_eq!(out, None);
    assert_eq!(order.borrow().len(), 0);
}

#[test]
fn zero_string_truthy() {
    // The «0» id — a NON-EMPTY string → TRUTHY → the lookup RUNS
    // (the JS truthiness family; probe P1 guard mirror).
    let order = RefCell::new(Vec::new());
    let out = run_gifw(&order, 7, Some("0"), &[("0", 42)]);
    assert_eq!(out, Some(42));
    assert_eq!(order.borrow()[0], "getElement:7:0");
}

#[test]
fn found_leg_exact() {
    // The found arm — 1 leg recording (window, id) + the handle
    // result (probe P1 found witness).
    let order = RefCell::new(Vec::new());
    let out = run_gifw(&order, 7, Some("tab-1"), &[("tab-1", 500)]);
    assert_eq!(out, Some(500));
    assert_eq!(*order.borrow(), vec!["getElement:7:tab-1".to_string()]);
}

#[test]
fn absent_element_leg_runs() {
    // The absent element — the leg RAN but the result is None
    // (JS null; probe P1 absent witness).
    let order = RefCell::new(Vec::new());
    let out = run_gifw(&order, 7, Some("tab-x"), &[("tab-1", 500)]);
    assert_eq!(out, None);
    assert_eq!(order.borrow().len(), 1);
}

#[test]
fn literal_leg_counts() {
    // The counts: the guard 0; the lookup 1.
    let guard = RefCell::new(Vec::new());
    run_gifw(&guard, 1, None, &[]);
    assert_eq!(guard.borrow().len(), 0);
    let lookup = RefCell::new(Vec::new());
    run_gifw(&lookup, 1, Some("x"), &[]);
    assert_eq!(lookup.borrow().len(), 1);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the arms stable (no drift).
    for i in 0..1000u64 {
        let guard = RefCell::new(Vec::new());
        let out = run_gifw(&guard, i, Some(""), &[]);
        assert_eq!(out, None, "iteration {i}");
        assert_eq!(guard.borrow().len(), 0, "iteration {i}");
        let lookup = RefCell::new(Vec::new());
        let out2 = run_gifw(&lookup, i, Some("a"), &[("a", i)]);
        assert_eq!(out2, Some(i), "iteration {i}");
        assert_eq!(lookup.borrow().len(), 1, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX window + a 4096-char id flow verbatim.
    let long = "z".repeat(4096);
    let order = RefCell::new(Vec::new());
    let out = run_gifw(&order, u64::MAX, Some(&long), &[(&long, u64::MAX)]);
    assert_eq!(out, Some(u64::MAX));
    assert_eq!(order.borrow()[0], format!("getElement:{}:{long}", u64::MAX));
}
