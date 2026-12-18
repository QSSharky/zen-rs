// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test:
// `removeTabContainersDragoverClass(hideIndicator = true)` —
// `src/zen/tabs/ZenPinnedTabManager.mjs:1025` (Q3027 — size 7 —
// PUBLIC): the dragIndicator remove leg + the hideIndicator guard
// → the optional-chain removeAttribute(«open») arm — 1/2 legs.
// Citation: ZenPinnedTabManager.mjs:1025 — the queue row Q3027
// (own line, exact, no range). Pins from probe b234_probe.js P4
// (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::tabs::remove_tab_containers_dragover_class;
use std::cell::RefCell;

fn run_rtcd(
    order: &RefCell<Vec<String>>,
    hide_indicator: bool,
    drag_indicator: u64,
    active_workspace_indicator: Option<u64>,
) {
    remove_tab_containers_dragover_class(
        hide_indicator,
        drag_indicator,
        active_workspace_indicator,
        |handle| {
            order.borrow_mut().push(format!("removeIndicator:{handle}"));
        },
        |handle, attr| {
            order
                .borrow_mut()
                .push(format!("removeAttr:{handle}:{attr}"));
        },
    );
}

fn reference_rtcd(
    order: &RefCell<Vec<String>>,
    hide_indicator: bool,
    drag_indicator: u64,
    active_workspace_indicator: Option<u64>,
) {
    // Independent test reference for the original body
    // (ZenPinnedTabManager.mjs:1025-1031): the remove leg + the
    // hideIndicator guard + the optional-chain arm.
    order
        .borrow_mut()
        .push(format!("removeIndicator:{drag_indicator}"));
    if hide_indicator {
        if let Some(indicator) = active_workspace_indicator {
            order
                .borrow_mut()
                .push(format!("removeAttr:{indicator}:open"));
        }
    }
}

#[test]
fn unit_reference_matrix() {
    // The port legs equal the independent reference (the full arm
    // + the guard corners).
    let port = RefCell::new(Vec::new());
    let reference = RefCell::new(Vec::new());
    run_rtcd(&port, true, 44, Some(55));
    reference_rtcd(&reference, true, 44, Some(55));
    assert_eq!(*port.borrow(), *reference.borrow());
    run_rtcd(&port, false, 44, Some(55));
    reference_rtcd(&reference, false, 44, Some(55));
    assert_eq!(*port.borrow(), *reference.borrow());
}

#[test]
fn full_arm() {
    // The FULL arm — 2 legs: the remove leg + the removeAttribute
    // «open» (the probe P4 full witness).
    let order = RefCell::new(Vec::new());
    run_rtcd(&order, true, 44, Some(55));
    assert_eq!(
        *order.borrow(),
        vec![
            "removeIndicator:44".to_string(),
            "removeAttr:55:open".to_string(),
        ]
    );
}

#[test]
fn absent_indicator_arm() {
    // hideIndicator=true + the indicator None (the optional chain
    // short-circuits) — 1 leg (the probe P4 absent witness).
    let order = RefCell::new(Vec::new());
    run_rtcd(&order, true, 44, None);
    assert_eq!(*order.borrow(), vec!["removeIndicator:44".to_string()]);
}

#[test]
fn hidden_guard_arm() {
    // hideIndicator=false — the guard blocks the removeAttribute
    // leg — 1 leg (the probe P4 hidden witness).
    let order = RefCell::new(Vec::new());
    run_rtcd(&order, false, 44, Some(55));
    assert_eq!(*order.borrow(), vec!["removeIndicator:44".to_string()]);
}

#[test]
fn verbatim_open_attribute_pin() {
    // The VERBATIM «open» attribute name rides the seam leg.
    let order = RefCell::new(Vec::new());
    run_rtcd(&order, true, 44, Some(55));
    assert_eq!(order.borrow()[1], "removeAttr:55:open");
}

#[test]
fn literal_leg_counts() {
    // The counts: the hidden/absent arms 1; the full arm 2.
    let hidden = RefCell::new(Vec::new());
    run_rtcd(&hidden, false, 1, Some(2));
    assert_eq!(hidden.borrow().len(), 1);
    let absent = RefCell::new(Vec::new());
    run_rtcd(&absent, true, 1, None);
    assert_eq!(absent.borrow().len(), 1);
    let full = RefCell::new(Vec::new());
    run_rtcd(&full, true, 1, Some(2));
    assert_eq!(full.borrow().len(), 2);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the arms stable (no drift).
    for i in 0..1000u64 {
        let full = RefCell::new(Vec::new());
        run_rtcd(&full, true, i, Some(i + 1));
        assert_eq!(full.borrow().len(), 2, "iteration {i}");
        let hidden = RefCell::new(Vec::new());
        run_rtcd(&hidden, false, i, Some(i + 1));
        assert_eq!(hidden.borrow().len(), 1, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles flow verbatim through both legs.
    let order = RefCell::new(Vec::new());
    run_rtcd(&order, true, u64::MAX, Some(u64::MAX));
    assert_eq!(
        *order.borrow(),
        vec![
            format!("removeIndicator:{}", u64::MAX),
            format!("removeAttr:{}:open", u64::MAX),
        ]
    );
}
