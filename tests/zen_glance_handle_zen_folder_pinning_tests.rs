// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#handleZenFolderPinning()` —
// `src/zen/glance/ZenGlanceManager.mjs:1881` (Q1287 — size 9):
// the OPTIONAL parentTab chain (None → the seam NEVER called) +
// the getBoolPref «zen.folders.owned-tabs-in-folder» + the &&
// short-circuit + the pinTab of the CURRENT tab — 1/2/3 legs.
// Citation: ZenGlanceManager.mjs:1881 — the queue row Q1287 (own
// line, exact, no range). Pins from probe b220_probe.js P3 (Node
// v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::handle_zen_folder_pinning;
use std::cell::RefCell;

/// The IN-TEST reference — the leg sequence.
fn ref_pin(parent_tab: Option<u64>, current_tab: u64, is_zen: bool, pref: bool) -> Vec<String> {
    let mut legs = Vec::new();
    if parent_tab.is_some() {
        legs.push(format!("isZenFolder:{}", parent_tab.unwrap()));
    }
    legs.push("getBoolPref:zen.folders.owned-tabs-in-folder".to_string());
    if pref && is_zen {
        legs.push(format!("pinTab:{current_tab}"));
    }
    legs
}

fn run_pin(
    order: &RefCell<Vec<String>>,
    parent_tab: Option<u64>,
    current_tab: u64,
    is_zen_result: bool,
    pref_result: bool,
) {
    handle_zen_folder_pinning(
        parent_tab,
        current_tab,
        |tab| {
            order.borrow_mut().push(format!("isZenFolder:{tab}"));
            is_zen_result
        },
        |pref| {
            order.borrow_mut().push(format!("getBoolPref:{pref}"));
            pref_result
        },
        |tab| order.borrow_mut().push(format!("pinTab:{tab}")),
    );
}

#[test]
fn unit_reference_full_path() {
    // P3: the reference full path matches.
    let order = RefCell::new(Vec::new());
    run_pin(&order, Some(55), 66, true, true);
    assert_eq!(*order.borrow(), ref_pin(Some(55), 66, true, true));
    assert_eq!(order.borrow().len(), 3);
}

#[test]
fn order_exact_sequence() {
    // P3: the EXACT order — chain (const line) → getBoolPref →
    // pinTab (the && left-to-right).
    let order = RefCell::new(Vec::new());
    run_pin(&order, Some(55), 66, true, true);
    assert_eq!(
        *order.borrow(),
        vec![
            "isZenFolder:55",
            "getBoolPref:zen.folders.owned-tabs-in-folder",
            "pinTab:66",
        ]
    );
}

#[test]
fn verbatim_pref_literal() {
    // P3: «zen.folders.owned-tabs-in-folder» is VERBATIM (the
    // port-side literal through the seam).
    let order = RefCell::new(Vec::new());
    run_pin(&order, Some(1), 2, true, true);
    assert!(order
        .borrow()
        .contains(&"getBoolPref:zen.folders.owned-tabs-in-folder".to_string()));
}

#[test]
fn pref_false_short_circuit() {
    // P3: the pref-false corner — the && short-circuit: NO pinTab
    // (the chain + pref legs STILL run — 2 legs).
    let order = RefCell::new(Vec::new());
    run_pin(&order, Some(55), 66, true, false);
    let legs = order.borrow();
    assert_eq!(legs.len(), 2);
    assert!(!legs.iter().any(|l| l.starts_with("pinTab")));
}

#[test]
fn flag_false_no_pin() {
    // P3: the flag-false corner — NO pinTab (2 legs).
    let order = RefCell::new(Vec::new());
    run_pin(&order, Some(55), 66, false, true);
    let legs = order.borrow();
    assert_eq!(legs.len(), 2);
    assert!(!legs.iter().any(|l| l.starts_with("pinTab")));
}

#[test]
fn both_false_one_leg() {
    // P3: BOTH false — the chain + pref legs, NO pinTab (2 legs).
    let order = RefCell::new(Vec::new());
    run_pin(&order, Some(55), 66, false, false);
    assert_eq!(order.borrow().len(), 2);
}

#[test]
fn parent_null_chain_seam_never_called() {
    // P3: the parentTab-None corner — the chain seam is NEVER
    // called (short-circuit); the pref leg runs; the flag is
    // false → NO pinTab (1 leg — the probe P3 null witness).
    let order = RefCell::new(Vec::new());
    run_pin(&order, None, 66, true, true);
    let legs = order.borrow();
    assert_eq!(legs.len(), 1);
    assert_eq!(legs[0], "getBoolPref:zen.folders.owned-tabs-in-folder");
    assert!(!legs.iter().any(|l| l.starts_with("isZenFolder")));
    assert!(!legs.iter().any(|l| l.starts_with("pinTab")));
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the full path ALWAYS 3 legs; the corners
    // stable (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_pin(&order, Some(i), i + 1, true, true);
        assert_eq!(order.borrow().len(), 3, "iteration {i}");
        assert_eq!(
            order.borrow()[2],
            format!("pinTab:{}", i + 1),
            "iteration {i}"
        );
        // The null corner — ALWAYS 1 leg.
        let null_order = RefCell::new(Vec::new());
        run_pin(&null_order, None, i, true, true);
        assert_eq!(null_order.borrow().len(), 1, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles — the pin carries the CURRENT tab.
    let order = RefCell::new(Vec::new());
    run_pin(&order, Some(u64::MAX), u64::MAX, true, true);
    let legs = order.borrow();
    assert_eq!(legs[0], format!("isZenFolder:{}", u64::MAX));
    assert_eq!(legs[2], format!("pinTab:{}", u64::MAX));
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    run_pin(&zero, Some(0), 0, true, true);
    assert_eq!(zero.borrow()[2], "pinTab:0");
}
