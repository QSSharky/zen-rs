// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `addZapSelectorToActive(selector, domain,
// mode = "zap")` — `src/zen/boosts/ZenBoostsManager.sys.mjs:357` (Q0543 —
// size 14, SYNC): the falsy-boost guard with the VERBATIM console.error
// message, the includes-check (no duplicate), the default mode "zap", the
// three-leg order on the B247 DONE seams; the in-place push is witnessed
// through the returned final list (the written-state convention). Pins
// from probe b251_probe.js Z1–Z9 (Node v24 host-language reimplementation;
// NOT original-code runs).
use rewritten_rust::zen::boosts::add_zap_selector_to_active;
use std::cell::RefCell;

/// The VERBATIM guard message — an independent byte-for-byte witness.
const NULL_MSG: &str = "[ZenBoostsManager] Active boost is null";

/// The IN-TEST reference — an independent add model (the includes-check +
/// push outcome).
fn ref_add(existing: &[String], selector: &str) -> Vec<String> {
    let mut list = existing.to_vec();
    if !list.iter().any(|e| e.as_str() == selector) {
        list.push(selector.to_string());
    }
    list
}

#[test]
fn unit_falsy_boost_error_then_silent() {
    // Z1: the falsy boost → the console.error leg with the VERBATIM message
    // and NOTHING else (the return precedes every other leg; the written
    // state is None = the JS `return;`).
    let order = RefCell::new(Vec::new());
    let out = add_zap_selector_to_active(
        ".a",
        Some("d.com"),
        None,
        |msg| order.borrow_mut().push(format!("error:{msg}")),
        |_| None,
        |_, _| unreachable!("selectors must not run after the guard"),
        |_| unreachable!("update must not run after the guard"),
    );
    assert_eq!(*order.borrow(), vec![format!("error:{NULL_MSG}")]);
    assert!(out.is_none());
}

#[test]
fn unit_guard_message_verbatim_bytes() {
    // Z9: the message bytes are EXACT (the sibling clear :457 guard reuses
    // the same string — data, ported verbatim).
    assert_eq!(NULL_MSG, "[ZenBoostsManager] Active boost is null");
    let order = RefCell::new(Vec::new());
    add_zap_selector_to_active(
        ".a",
        None,
        None,
        |msg| order.borrow_mut().push(msg.to_string()),
        |_| None,
        |_, _| Vec::new(),
        |_| (),
    );
    assert_eq!(order.borrow()[0], NULL_MSG);
}

#[test]
fn unit_truthy_three_legs_order() {
    // Z2/Z7b: selectors → update (the load leg precedes — host-wired; the
    // JS statement order holds; the written state is Some).
    let order = RefCell::new(Vec::new());
    let out = add_zap_selector_to_active(
        ".a",
        Some("d.com"),
        None,
        |_| (),
        |_| Some(7),
        |m, _| {
            order.borrow_mut().push(format!("selectors:{m}"));
            vec![".b".to_string()]
        },
        |h| order.borrow_mut().push(format!("update:{h}")),
    );
    assert_eq!(*order.borrow(), vec!["selectors:zap", "update:7"]);
    assert_eq!(out, Some(vec![".b".to_string(), ".a".to_string()]));
}

#[test]
fn unit_new_selector_pushed() {
    // Z3: a NEW selector extends the list (the push leg — the returned
    // final state witnesses it).
    let out = add_zap_selector_to_active(
        ".a",
        Some("d.com"),
        None,
        |_| (),
        |_| Some(7),
        |_, _| vec![".b".to_string()],
        |_| (),
    );
    assert_eq!(
        out,
        Some(vec![".b".to_string(), ".a".to_string()]),
        "the push appends at the tail"
    );
}

#[test]
fn unit_existing_selector_no_duplicate() {
    // Z4: an EXISTING selector does NOT duplicate (the includes-check).
    let out = add_zap_selector_to_active(
        ".a",
        Some("d.com"),
        None,
        |_| (),
        |_| Some(7),
        |_, _| vec![".b".to_string(), ".a".to_string()],
        |_| (),
    );
    assert_eq!(out, Some(vec![".b".to_string(), ".a".to_string()]));
}

#[test]
fn unit_default_mode_zap() {
    // Z5: the default parameter mode = "zap" resolves port-side (None → "zap").
    let order = RefCell::new(Vec::new());
    add_zap_selector_to_active(
        ".a",
        Some("d.com"),
        None,
        |_| (),
        |_| Some(7),
        |m, _| {
            order.borrow_mut().push(m.to_string());
            Vec::new()
        },
        |_| (),
    );
    assert_eq!(order.borrow()[0], "zap");
}

#[test]
fn unit_explicit_focus_flows() {
    // Z6: an explicit "focus" mode flows verbatim into the selectors leg.
    let order = RefCell::new(Vec::new());
    add_zap_selector_to_active(
        ".a",
        Some("d.com"),
        Some("focus"),
        |_| (),
        |_| Some(7),
        |m, _| {
            order.borrow_mut().push(m.to_string());
            Vec::new()
        },
        |_| (),
    );
    assert_eq!(order.borrow()[0], "focus");
}

#[test]
fn unit_update_leg_same_handle() {
    // Z7: the updateBoost leg receives the SAME resolved handle.
    let handles = RefCell::new(Vec::new());
    add_zap_selector_to_active(
        ".a",
        Some("d.com"),
        None,
        |_| (),
        |_| Some(42),
        |_, _| Vec::new(),
        |h| handles.borrow_mut().push(h),
    );
    assert_eq!(*handles.borrow(), vec![42]);
}

#[test]
fn purity_1000_guard_and_push_matrix() {
    // Purity x1000: the guard decision + the push outcome match the
    // independent reference over the spread (boost presence, selector
    // presence, mode) — stable answers, no drift.
    for i in 0..1000 {
        let boost = if i % 3 == 0 { None } else { Some(7) };
        let existing = if i % 2 == 0 {
            vec![".a".to_string()]
        } else {
            vec![]
        };
        let order = RefCell::new(Vec::new());
        let out = add_zap_selector_to_active(
            ".a",
            Some("d.com"),
            if i % 5 == 0 { Some("focus") } else { None },
            |msg| order.borrow_mut().push(format!("error:{msg}")),
            |_| boost,
            |_, _| existing.clone(),
            |_| (),
        );
        let expect_error = boost.is_none();
        let has_error = order.borrow().iter().any(|e| e.starts_with("error:"));
        assert_eq!(has_error, expect_error, "case {i}");
        let expect = boost.map(|_| ref_add(&existing, ".a"));
        assert_eq!(out, expect, "case {i}: written state vs reference");
    }
}
