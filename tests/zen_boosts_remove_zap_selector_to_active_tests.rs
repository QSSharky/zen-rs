// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `removeZapSelectorToActive(selector, domain,
// mode = "zap")` — `src/zen/boosts/ZenBoostsManager.sys.mjs:379` (Q0544 —
// size 15, SYNC): the MIRROR of the adder — the SAME falsy guard with the
// SAME VERBATIM message; the conditional indexOf/splice removal (FIRST
// occurrence only); QUIRK: the updateBoost leg runs UNCONDITIONALLY after
// the guard (even when nothing was removed). Pins from probe b251_probe.js
// R1–R7 (Node v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::{add_zap_selector_to_active, remove_zap_selector_to_active};
use std::cell::RefCell;

/// The VERBATIM guard message — an independent byte-for-byte witness.
const NULL_MSG: &str = "[ZenBoostsManager] Active boost is null";

/// The IN-TEST reference — an independent remove model (the indexOf +
/// splice outcome).
fn ref_remove(existing: &[String], selector: &str) -> Vec<String> {
    let mut list = existing.to_vec();
    if let Some(i) = list.iter().position(|e| e.as_str() == selector) {
        list.remove(i);
    }
    list
}

#[test]
fn unit_falsy_boost_error_then_silent() {
    // R1: the falsy boost → the console.error leg with the VERBATIM message
    // and NOTHING else (the written state is None = the JS `return;`).
    let order = RefCell::new(Vec::new());
    let out = remove_zap_selector_to_active(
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
fn unit_present_selector_spliced() {
    // R2: a PRESENT selector is removed (the splice leg — the returned
    // final state witnesses it).
    let out = remove_zap_selector_to_active(
        ".a",
        Some("d.com"),
        None,
        |_| (),
        |_| Some(7),
        |_, _| vec![".a".to_string(), ".b".to_string()],
        |_| (),
    );
    assert_eq!(out, Some(vec![".b".to_string()]));
}

#[test]
fn unit_absent_selector_no_splice() {
    // R3: an ABSENT selector leaves the list unchanged (indexOf === -1).
    let out = remove_zap_selector_to_active(
        ".z",
        Some("d.com"),
        None,
        |_| (),
        |_| Some(7),
        |_, _| vec![".a".to_string(), ".b".to_string()],
        |_| (),
    );
    assert_eq!(out, Some(vec![".a".to_string(), ".b".to_string()]));
}

#[test]
fn unit_update_unconditional_when_absent() {
    // R3b QUIRK: the updateBoost leg runs EVEN WHEN the selector was absent
    // and nothing changed (the JS calls updateBoost after the conditional
    // splice — unconditionally).
    let order = RefCell::new(Vec::new());
    remove_zap_selector_to_active(
        ".z",
        Some("d.com"),
        None,
        |_| (),
        |_| Some(7),
        |_, _| vec![".a".to_string()],
        |h| order.borrow_mut().push(format!("update:{h}")),
    );
    assert_eq!(*order.borrow(), vec!["update:7"]);
}

#[test]
fn unit_first_occurrence_removed_only() {
    // R5: indexOf removes the FIRST occurrence only — duplicates keep the
    // tail (the splice removes ONE element at the found index).
    let out = remove_zap_selector_to_active(
        ".a",
        Some("d.com"),
        None,
        |_| (),
        |_| Some(7),
        |_, _| vec![".a".to_string(), ".a".to_string(), ".b".to_string()],
        |_| (),
    );
    assert_eq!(out, Some(vec![".a".to_string(), ".b".to_string()]));
}

#[test]
fn unit_default_mode_zap() {
    // R4: the default parameter mode = "zap" resolves port-side (None → "zap").
    let order = RefCell::new(Vec::new());
    remove_zap_selector_to_active(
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
fn family_mirror_with_adder() {
    // R6 mirror: the adder and the remover share the falsy-guard decision —
    // the SAME VERBATIM message, the SAME silence-after, the SAME None
    // written state (the guard shapes are identical).
    for &truthy in &[false, true] {
        let add_order = RefCell::new(Vec::new());
        let add_out = add_zap_selector_to_active(
            ".x",
            Some("d.com"),
            None,
            |msg| add_order.borrow_mut().push(msg.to_string()),
            |_| if truthy { Some(7) } else { None },
            |_, _| Vec::new(),
            |_| (),
        );
        let rem_order = RefCell::new(Vec::new());
        let rem_out = remove_zap_selector_to_active(
            ".x",
            Some("d.com"),
            None,
            |msg| rem_order.borrow_mut().push(msg.to_string()),
            |_| if truthy { Some(7) } else { None },
            |_, _| Vec::new(),
            |_| (),
        );
        assert_eq!(
            *add_order.borrow(),
            *rem_order.borrow(),
            "guard messages diverge at truthy={truthy}"
        );
        assert_eq!(
            add_out.is_none(),
            rem_out.is_none(),
            "written states diverge"
        );
    }
}

#[test]
fn purity_1000_guard_and_splice_matrix() {
    // Purity x1000: the guard decision + the splice outcome match the
    // independent reference over the spread (boost presence, selector
    // presence/duplication, mode) — stable answers, no drift.
    for i in 0..1000 {
        let boost = if i % 3 == 0 { None } else { Some(7) };
        let existing = match i % 4 {
            0 => vec![".a".to_string()],
            1 => vec![".a".to_string(), ".a".to_string()],
            2 => vec![".b".to_string()],
            _ => vec![],
        };
        let order = RefCell::new(Vec::new());
        let out = remove_zap_selector_to_active(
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
        let expect = boost.map(|_| ref_remove(&existing, ".a"));
        assert_eq!(out, expect, "case {i}: written state vs reference");
    }
}
