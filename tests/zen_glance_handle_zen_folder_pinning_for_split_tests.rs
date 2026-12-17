// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#handleZenFolderPinningForSplit(parentTab)` —
// `src/zen/glance/ZenGlanceManager.mjs:2050` (Q1295 — size 9):
// the PINNING PAIR sibling — the body IDENTICAL to the field
// variant (the chain source is the PARAMETER parentTab; the pin
// target remains the CURRENT tab) — 1/2/3 legs. Citation:
// ZenGlanceManager.mjs:2050 — the queue row Q1295 (own line,
// exact, no range). Pins from probe b220_probe.js P5 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::handle_zen_folder_pinning_for_split;
use std::cell::RefCell;

/// The IN-TEST reference — the leg sequence.
fn ref_split(parent_tab: Option<u64>, current_tab: u64, is_zen: bool, pref: bool) -> Vec<String> {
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

fn run_split(
    order: &RefCell<Vec<String>>,
    parent_tab: Option<u64>,
    current_tab: u64,
    is_zen_result: bool,
    pref_result: bool,
) {
    handle_zen_folder_pinning_for_split(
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
    // P5: the reference full path matches.
    let order = RefCell::new(Vec::new());
    run_split(&order, Some(121), 131, true, true);
    assert_eq!(*order.borrow(), ref_split(Some(121), 131, true, true));
    assert_eq!(order.borrow().len(), 3);
}

#[test]
fn order_exact_sequence() {
    // P5: the EXACT order — chain → getBoolPref → pinTab.
    let order = RefCell::new(Vec::new());
    run_split(&order, Some(121), 131, true, true);
    assert_eq!(
        *order.borrow(),
        vec![
            "isZenFolder:121",
            "getBoolPref:zen.folders.owned-tabs-in-folder",
            "pinTab:131",
        ]
    );
}

#[test]
fn verbatim_pref_literal() {
    // P5: «zen.folders.owned-tabs-in-folder» is VERBATIM (the
    // pair shares the literal).
    let order = RefCell::new(Vec::new());
    run_split(&order, Some(1), 2, true, true);
    assert!(order
        .borrow()
        .contains(&"getBoolPref:zen.folders.owned-tabs-in-folder".to_string()));
}

#[test]
fn pair_mirror_with_field_variant() {
    // P5: the PAIR pin — the split variant MIRRORS the field
    // variant (handle_zen_folder_pinning): the SAME leg shape for
    // the SAME inputs (the chain source differs — field vs
    // parameter — the observable legs are identical).
    let field_order = RefCell::new(Vec::new());
    rewritten_rust::zen::glance::handle_zen_folder_pinning(
        Some(55),
        66,
        |tab| {
            field_order.borrow_mut().push(format!("isZenFolder:{tab}"));
            true
        },
        |pref| {
            field_order.borrow_mut().push(format!("getBoolPref:{pref}"));
            true
        },
        |tab| field_order.borrow_mut().push(format!("pinTab:{tab}")),
    );
    let split_order = RefCell::new(Vec::new());
    run_split(&split_order, Some(55), 66, true, true);
    assert_eq!(*field_order.borrow(), *split_order.borrow());
}

#[test]
fn pref_false_short_circuit() {
    // P5: the pref-false corner — NO pinTab (2 legs).
    let order = RefCell::new(Vec::new());
    run_split(&order, Some(121), 131, true, false);
    let legs = order.borrow();
    assert_eq!(legs.len(), 2);
    assert!(!legs.iter().any(|l| l.starts_with("pinTab")));
}

#[test]
fn parent_null_chain_seam_never_called() {
    // P5: the parentTab-None corner — the chain seam NEVER called;
    // the pref leg runs; NO pinTab (1 leg — the probe P5 witness).
    let order = RefCell::new(Vec::new());
    run_split(&order, None, 131, true, true);
    let legs = order.borrow();
    assert_eq!(legs.len(), 1);
    assert!(!legs.iter().any(|l| l.starts_with("isZenFolder")));
    assert!(!legs.iter().any(|l| l.starts_with("pinTab")));
}

#[test]
fn pin_target_is_current_not_parameter() {
    // P5: the pin carries the CURRENT tab — NOT the parentTab
    // parameter (the pair invariant — the leg-flow witness).
    let order = RefCell::new(Vec::new());
    run_split(&order, Some(121), 131, true, true);
    let legs = order.borrow();
    assert_eq!(legs[2], "pinTab:131");
    assert_ne!(legs[2], "pinTab:121");
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the full path ALWAYS 3 legs; the null
    // corner ALWAYS 1 leg (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_split(&order, Some(i), i + 1, true, true);
        assert_eq!(order.borrow().len(), 3, "iteration {i}");
        let null_order = RefCell::new(Vec::new());
        run_split(&null_order, None, i, true, true);
        assert_eq!(null_order.borrow().len(), 1, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles — the pin carries the CURRENT tab.
    let order = RefCell::new(Vec::new());
    run_split(&order, Some(u64::MAX), u64::MAX, true, true);
    let legs = order.borrow();
    assert_eq!(legs[0], format!("isZenFolder:{}", u64::MAX));
    assert_eq!(legs[2], format!("pinTab:{}", u64::MAX));
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    run_split(&zero, Some(0), 0, true, true);
    assert_eq!(zero.borrow()[2], "pinTab:0");
}
