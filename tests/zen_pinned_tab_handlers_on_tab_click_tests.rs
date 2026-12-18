// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `async _onTabClick(e)` —
// `src/zen/tabs/ZenPinnedTabManager.mjs:171` (Q2998 — size 10 —
// ASYNC — PRIVATE): the closest-read host-side + the
// `button === 1 && tab` guard + the VERBATIM pref key + the AWAIT
// onCloseTabShortcut Q3010 delegation — 0/2 legs. Citation:
// ZenPinnedTabManager.mjs:171 — the queue row Q2998 (own line,
// exact, no range). Leading-`_` dropped (B171). Pins from probe
// b234_probe.js P2 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::tabs::on_tab_click;
use std::cell::RefCell;

fn run_otc(
    order: &RefCell<Vec<String>>,
    event: u64,
    button: u64,
    tab: Option<u64>,
    pref_value: bool,
) {
    on_tab_click(
        event,
        button,
        tab,
        |key| {
            order.borrow_mut().push(format!("getBoolPref:{key}"));
            pref_value
        },
        |event, tab, close_if_pending| {
            order
                .borrow_mut()
                .push(format!("closeTabShortcut:{event}:{tab}:{close_if_pending}"));
        },
    );
}

fn reference_otc(
    order: &RefCell<Vec<String>>,
    event: u64,
    button: u64,
    tab: Option<u64>,
    pref_value: bool,
) {
    // Independent test reference for the original body
    // (ZenPinnedTabManager.mjs:171-180): the button===1 && tab
    // guard + the pref key + the AWAIT delegation.
    if button == 1 {
        if let Some(tab) = tab {
            order
                .borrow_mut()
                .push("getBoolPref:zen.pinned-tab-manager.wheel-close-if-pending".to_string());
            order
                .borrow_mut()
                .push(format!("closeTabShortcut:{event}:{tab}:{pref_value}"));
        }
    }
}

#[test]
fn unit_reference_matrix() {
    // The port legs equal the independent reference (the full arm
    // + the guard corners).
    let port = RefCell::new(Vec::new());
    let reference = RefCell::new(Vec::new());
    run_otc(&port, 1, 1, Some(22), true);
    reference_otc(&reference, 1, 1, Some(22), true);
    assert_eq!(*port.borrow(), *reference.borrow());
    run_otc(&port, 2, 0, Some(22), false);
    reference_otc(&reference, 2, 0, Some(22), false);
    assert_eq!(*port.borrow(), *reference.borrow());
}

#[test]
fn wrong_button_zero_legs() {
    // button ≠ 1 (0/2/u64::MAX) → 0 legs — the pref + delegation
    // legs NEVER run (the probe P2 wrongButton witness).
    for button in [0u64, 2, u64::MAX] {
        let order = RefCell::new(Vec::new());
        run_otc(&order, 1, button, Some(22), true);
        assert_eq!(order.borrow().len(), 0, "button {button}");
    }
}

#[test]
fn no_tab_zero_legs() {
    // button === 1 + tab None (the closest chain answered null) →
    // 0 legs (the probe P2 noTab witness).
    let order = RefCell::new(Vec::new());
    run_otc(&order, 1, 1, None, true);
    assert_eq!(order.borrow().len(), 0);
}

#[test]
fn full_path_legs() {
    // The FULL arm — 2 legs in the EXACT JS order: the pref leg
    // FIRST, the AWAIT delegation SECOND (the probe P2 full
    // witness).
    let order = RefCell::new(Vec::new());
    run_otc(&order, 1, 1, Some(22), true);
    assert_eq!(
        *order.borrow(),
        vec![
            "getBoolPref:zen.pinned-tab-manager.wheel-close-if-pending".to_string(),
            "closeTabShortcut:1:22:true".to_string(),
        ]
    );
}

#[test]
fn verbatim_pref_key_pin() {
    // The VERBATIM pref key rides the seam leg (the port-side
    // literal through the seam).
    let order = RefCell::new(Vec::new());
    run_otc(&order, 1, 1, Some(22), false);
    assert_eq!(
        order.borrow()[0],
        "getBoolPref:zen.pinned-tab-manager.wheel-close-if-pending"
    );
}

#[test]
fn delegation_flow() {
    // The event/tab/closeIfPending flow verbatim into the
    // delegation (the options object flattened — the probe P2
    // delegation witness).
    let order = RefCell::new(Vec::new());
    run_otc(&order, 77, 1, Some(88), false);
    assert_eq!(order.borrow()[1], "closeTabShortcut:77:88:false");
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the guard matrix stable (no drift).
    for i in 0..1000u64 {
        let full = RefCell::new(Vec::new());
        run_otc(&full, i, 1, Some(i), i % 2 == 0);
        assert_eq!(full.borrow().len(), 2, "iteration {i}");
        let wrong = RefCell::new(Vec::new());
        run_otc(&wrong, i, i + 2, Some(i), true);
        assert_eq!(wrong.borrow().len(), 0, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX event/tab handles flow verbatim through the legs.
    let order = RefCell::new(Vec::new());
    run_otc(&order, u64::MAX, 1, Some(u64::MAX), true);
    assert_eq!(
        order.borrow()[1],
        format!("closeTabShortcut:{}:{}:true", u64::MAX, u64::MAX)
    );
}
