// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get dragIndicator()` —
// `src/zen/tabs/ZenPinnedTabManager.mjs:1033` (Q3028 — size 8 —
// PUBLIC GETTER): the lazy-init ladder (the TRUTHINESS guard +
// createElement(«div») + setId(«zen-drag-indicator») +
// appendChild) — 0/3 legs. Citation: ZenPinnedTabManager.mjs:1033
// — the queue row Q3028 (own line, exact, no range). Pins from
// probe b234_probe.js P5 (Node v24 host-language reimplementation;
// NOT original-code runs).
use rewritten_rust::zen::tabs::drag_indicator;
use std::cell::RefCell;

fn run_di(order: &RefCell<Vec<String>>, existing: Option<u64>, fresh: u64) -> u64 {
    drag_indicator(
        existing,
        |tag| {
            order.borrow_mut().push(format!("createElement:{tag}"));
            fresh
        },
        |element, id| {
            order.borrow_mut().push(format!("setId:{element}:{id}"));
        },
        |element| {
            order.borrow_mut().push(format!("appendChild:{element}"));
        },
    )
}

fn reference_di(order: &RefCell<Vec<String>>, existing: Option<u64>, fresh: u64) -> u64 {
    // Independent test reference for the original getter
    // (ZenPinnedTabManager.mjs:1033-1040): the lazy-init ladder.
    match existing {
        Some(element) => element,
        None => {
            order.borrow_mut().push("createElement:div".to_string());
            order
                .borrow_mut()
                .push(format!("setId:{fresh}:zen-drag-indicator"));
            order.borrow_mut().push(format!("appendChild:{fresh}"));
            fresh
        }
    }
}

#[test]
fn unit_reference_ladder() {
    // The port legs equal the independent reference (both arms).
    let port = RefCell::new(Vec::new());
    let reference = RefCell::new(Vec::new());
    let p = run_di(&port, None, 99);
    let r = reference_di(&reference, None, 99);
    assert_eq!(*port.borrow(), *reference.borrow());
    assert_eq!(p, r);
    let p2 = run_di(&port, Some(77), 99);
    let r2 = reference_di(&reference, Some(77), 99);
    assert_eq!(p2, r2);
}

#[test]
fn cached_shortcircuit() {
    // The CACHED arm (existing Some) — 0 legs + the element flows
    // back UNCHANGED (the probe P5 cached witness).
    let order = RefCell::new(Vec::new());
    let out = run_di(&order, Some(77), 99);
    assert_eq!(out, 77);
    assert_eq!(order.borrow().len(), 0);
}

#[test]
fn fresh_ladder_order() {
    // The FRESH arm — 3 legs in the EXACT JS order: createElement
    // + setId + appendChild (the probe P5 ladder-order witness).
    let order = RefCell::new(Vec::new());
    let out = run_di(&order, None, 99);
    assert_eq!(out, 99);
    assert_eq!(
        *order.borrow(),
        vec![
            "createElement:div".to_string(),
            "setId:99:zen-drag-indicator".to_string(),
            "appendChild:99".to_string(),
        ]
    );
}

#[test]
fn verbatim_literals_pin() {
    // The VERBATIM literals ride the port side: «div» (the tag) +
    // «zen-drag-indicator» (the id).
    let order = RefCell::new(Vec::new());
    run_di(&order, None, 99);
    let legs = order.borrow();
    assert_eq!(legs[0], "createElement:div");
    assert!(legs[1].ends_with("zen-drag-indicator"));
}

#[test]
fn literal_leg_counts() {
    // The counts: the cached 0; the fresh 3 (the two answer
    // shapes of the getter).
    let cached = RefCell::new(Vec::new());
    run_di(&cached, Some(1), 2);
    assert_eq!(cached.borrow().len(), 0);
    let fresh = RefCell::new(Vec::new());
    run_di(&fresh, None, 2);
    assert_eq!(fresh.borrow().len(), 3);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the arms stable (no drift).
    for i in 0..1000u64 {
        let cached = RefCell::new(Vec::new());
        assert_eq!(run_di(&cached, Some(i), i + 1), i, "iteration {i}");
        assert_eq!(cached.borrow().len(), 0, "iteration {i}");
        let fresh = RefCell::new(Vec::new());
        assert_eq!(run_di(&fresh, None, i + 1), i + 1, "iteration {i}");
        assert_eq!(fresh.borrow().len(), 3, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles: the cached element flows back; the fresh
    // ladder carries the handle verbatim.
    let cached = RefCell::new(Vec::new());
    assert_eq!(run_di(&cached, Some(u64::MAX), u64::MAX - 1), u64::MAX);
    let fresh = RefCell::new(Vec::new());
    let out = run_di(&fresh, None, u64::MAX);
    assert_eq!(out, u64::MAX);
    assert_eq!(fresh.borrow()[2], format!("appendChild:{}", u64::MAX));
}
