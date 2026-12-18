// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `resetPinChangedUrl(tab)` —
// `src/zen/tabs/ZenPinnedTabManager.mjs:988` (Q3025 — size 8 —
// PUBLIC): the «zen-pinned-changed» attribute guard + the
// removeAttribute×2 + removeProperty trio (the VERBATIM literals
// «zen-pinned-changed» / «had-zen-pinned-changed» /
// «--zen-original-tab-icon») — 1/4 legs. Citation:
// ZenPinnedTabManager.mjs:988 — the queue row Q3025 (own line,
// exact, no range). Pins from probe b234_probe.js P3 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::tabs::reset_pin_changed_url;
use std::cell::RefCell;

fn run_rpcu(order: &RefCell<Vec<String>>, tab: u64, has_attr: bool) {
    reset_pin_changed_url(
        tab,
        |handle, attr| {
            order.borrow_mut().push(format!("hasAttr:{handle}:{attr}"));
            has_attr
        },
        |handle, attr| {
            order
                .borrow_mut()
                .push(format!("removeAttr:{handle}:{attr}"));
        },
        |handle, prop| {
            order
                .borrow_mut()
                .push(format!("removeProp:{handle}:{prop}"));
        },
    );
}

fn reference_rpcu(order: &RefCell<Vec<String>>, tab: u64, has_attr: bool) {
    // Independent test reference for the original body
    // (ZenPinnedTabManager.mjs:988-995): the attribute guard +
    // the removeAttribute×2 + removeProperty trio.
    order
        .borrow_mut()
        .push(format!("hasAttr:{tab}:zen-pinned-changed"));
    if !has_attr {
        return;
    }
    order
        .borrow_mut()
        .push(format!("removeAttr:{tab}:zen-pinned-changed"));
    order
        .borrow_mut()
        .push(format!("removeAttr:{tab}:had-zen-pinned-changed"));
    order
        .borrow_mut()
        .push(format!("removeProp:{tab}:--zen-original-tab-icon"));
}

#[test]
fn unit_reference_delegation() {
    // The port legs equal the independent reference (both arms).
    let port = RefCell::new(Vec::new());
    let reference = RefCell::new(Vec::new());
    run_rpcu(&port, 33, true);
    reference_rpcu(&reference, 33, true);
    assert_eq!(*port.borrow(), *reference.borrow());
    run_rpcu(&port, 34, false);
    reference_rpcu(&reference, 34, false);
    assert_eq!(*port.borrow(), *reference.borrow());
}

#[test]
fn guard_short_circuit() {
    // The GUARD arm (no attribute) — 1 leg ONLY: the trio NEVER
    // runs (the probe P3 guard witness).
    let order = RefCell::new(Vec::new());
    run_rpcu(&order, 33, false);
    assert_eq!(
        *order.borrow(),
        vec!["hasAttr:33:zen-pinned-changed".to_string()]
    );
}

#[test]
fn trio_order() {
    // The FULL arm — 4 legs in the EXACT JS order: hasAttr guard +
    // removeAttr×2 + removeProperty (the probe P3 trio-order
    // witness).
    let order = RefCell::new(Vec::new());
    run_rpcu(&order, 33, true);
    assert_eq!(
        *order.borrow(),
        vec![
            "hasAttr:33:zen-pinned-changed".to_string(),
            "removeAttr:33:zen-pinned-changed".to_string(),
            "removeAttr:33:had-zen-pinned-changed".to_string(),
            "removeProp:33:--zen-original-tab-icon".to_string(),
        ]
    );
}

#[test]
fn verbatim_literals_pin() {
    // The VERBATIM literals ride the port side: «zen-pinned-
    // changed» (guard + first removal), «had-zen-pinned-changed»
    // (second removal), «--zen-original-tab-icon» (property).
    let order = RefCell::new(Vec::new());
    run_rpcu(&order, 33, true);
    let legs = order.borrow();
    assert!(legs[0].ends_with("zen-pinned-changed"));
    assert!(legs[1].ends_with("zen-pinned-changed"));
    assert!(legs[2].ends_with("had-zen-pinned-changed"));
    assert!(legs[3].ends_with("--zen-original-tab-icon"));
}

#[test]
fn literal_leg_counts() {
    // The counts: the guard 1; the full 4 (the two answer shapes).
    let guard = RefCell::new(Vec::new());
    run_rpcu(&guard, 1, false);
    assert_eq!(guard.borrow().len(), 1);
    let full = RefCell::new(Vec::new());
    run_rpcu(&full, 1, true);
    assert_eq!(full.borrow().len(), 4);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the arms stable (no drift).
    for i in 0..1000u64 {
        let guard = RefCell::new(Vec::new());
        run_rpcu(&guard, i, false);
        assert_eq!(guard.borrow().len(), 1, "iteration {i}");
        let full = RefCell::new(Vec::new());
        run_rpcu(&full, i, true);
        assert_eq!(full.borrow().len(), 4, "iteration {i}");
        assert_eq!(
            full.borrow()[3],
            format!("removeProp:{}:--zen-original-tab-icon", i),
            "iteration {i}"
        );
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handle flows verbatim through the trio.
    let order = RefCell::new(Vec::new());
    run_rpcu(&order, u64::MAX, true);
    let legs = order.borrow();
    assert_eq!(legs.len(), 4);
    assert_eq!(
        legs[1],
        format!("removeAttr:{}:zen-pinned-changed", u64::MAX)
    );
    assert_eq!(
        legs[3],
        format!("removeProp:{}:--zen-original-tab-icon", u64::MAX)
    );
}
