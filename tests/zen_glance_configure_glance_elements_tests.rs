// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#configureGlanceElements()` —
// `src/zen/glance/ZenGlanceManager.mjs:1481` (Q1270 — size 12):
// the closest «.browserSidebarContainer» chain + the classList
// add «zen-glance-background» + remove «zen-glance-overlay» +
// add «deck-selected» (container) + add «deck-selected» +
// add «zen-glance-overlay» (overlay) — 6 legs. Citation:
// ZenGlanceManager.mjs:1481 — the queue row Q1270 (own line,
// exact, no range). Pins from probe b221_probe.js P3 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::configure_glance_elements;
use std::cell::RefCell;

/// The IN-TEST reference — the 6-leg sequence.
fn ref_cge(parent_tab: u64, overlay: u64, sidebar: u64) -> Vec<String> {
    vec![
        format!("closest:{parent_tab}:.browserSidebarContainer"),
        format!("classAdd:{sidebar}:zen-glance-background"),
        format!("classRemove:{sidebar}:zen-glance-overlay"),
        format!("classAdd:{sidebar}:deck-selected"),
        format!("classAdd:{overlay}:deck-selected"),
        format!("classAdd:{overlay}:zen-glance-overlay"),
    ]
}

fn run_cge(order: &RefCell<Vec<String>>, parent_tab: u64, overlay: u64, sidebar_result: u64) {
    configure_glance_elements(
        parent_tab,
        overlay,
        |owner, sel| {
            order.borrow_mut().push(format!("closest:{owner}:{sel}"));
            sidebar_result
        },
        |owner, cls| order.borrow_mut().push(format!("classAdd:{owner}:{cls}")),
        |owner, cls| {
            order
                .borrow_mut()
                .push(format!("classRemove:{owner}:{cls}"))
        },
    );
}

#[test]
fn unit_reference_six_legs() {
    // P3: the reference 6-leg sequence matches the harness.
    let order = RefCell::new(Vec::new());
    run_cge(&order, 55, 66, 77);
    assert_eq!(*order.borrow(), ref_cge(55, 66, 77));
    assert_eq!(order.borrow().len(), 6);
}

#[test]
fn order_exact_sequence() {
    // P3: the EXACT order — closest → container add/remove/add →
    // overlay add/add (the JS source order).
    let order = RefCell::new(Vec::new());
    run_cge(&order, 55, 66, 77);
    assert_eq!(
        *order.borrow(),
        vec![
            "closest:55:.browserSidebarContainer",
            "classAdd:77:zen-glance-background",
            "classRemove:77:zen-glance-overlay",
            "classAdd:77:deck-selected",
            "classAdd:66:deck-selected",
            "classAdd:66:zen-glance-overlay",
        ]
    );
}

#[test]
fn verbatim_literals() {
    // P3: «.browserSidebarContainer» + the FOUR class literals
    // are VERBATIM.
    let order = RefCell::new(Vec::new());
    run_cge(&order, 1, 2, 3);
    let legs = order.borrow();
    assert!(legs.contains(&"closest:1:.browserSidebarContainer".to_string()));
    assert!(legs.contains(&"classAdd:3:zen-glance-background".to_string()));
    assert!(legs.contains(&"classRemove:3:zen-glance-overlay".to_string()));
    assert!(legs.contains(&"classAdd:3:deck-selected".to_string()));
    assert!(legs.contains(&"classAdd:2:deck-selected".to_string()));
    assert!(legs.contains(&"classAdd:2:zen-glance-overlay".to_string()));
}

#[test]
fn deck_selected_both_owners() {
    // P3: «deck-selected» lands on BOTH owners — the container
    // (leg 3) AND the overlay (leg 4) (the twin-add pin).
    let order = RefCell::new(Vec::new());
    run_cge(&order, 55, 66, 77);
    let legs = order.borrow();
    assert_eq!(legs[3], "classAdd:77:deck-selected");
    assert_eq!(legs[4], "classAdd:66:deck-selected");
    assert_eq!(
        legs.iter()
            .filter(|l| l.ends_with(":deck-selected"))
            .count(),
        2
    );
}

#[test]
fn container_class_trio() {
    // P3: the container receives the trio — background ADD +
    // overlay REMOVE + deck-selected ADD (the swap shape).
    let order = RefCell::new(Vec::new());
    run_cge(&order, 55, 66, 77);
    let legs = order.borrow();
    assert_eq!(legs[1], "classAdd:77:zen-glance-background");
    assert_eq!(legs[2], "classRemove:77:zen-glance-overlay");
    assert_eq!(legs[3], "classAdd:77:deck-selected");
}

#[test]
fn overlay_class_pair() {
    // P3: the overlay receives the pair — deck-selected ADD +
    // zen-glance-overlay ADD (the container's remove does NOT
    // touch the overlay — the owner split pin).
    let order = RefCell::new(Vec::new());
    run_cge(&order, 55, 66, 77);
    let legs = order.borrow();
    assert_eq!(legs[4], "classAdd:66:deck-selected");
    assert_eq!(legs[5], "classAdd:66:zen-glance-overlay");
    assert!(!legs.iter().any(|l| l.starts_with("classRemove:66")));
}

#[test]
fn literal_leg_counts() {
    // The counts: EXACTLY 1 closest + 4 classAdd + 1 classRemove
    // = 6 legs.
    let order = RefCell::new(Vec::new());
    run_cge(&order, 1, 2, 3);
    let legs = order.borrow();
    assert_eq!(legs.iter().filter(|l| l.starts_with("closest")).count(), 1);
    assert_eq!(legs.iter().filter(|l| l.starts_with("classAdd")).count(), 4);
    assert_eq!(
        legs.iter().filter(|l| l.starts_with("classRemove")).count(),
        1
    );
}

#[test]
fn purity_x1000() {
    // 1000 iterations — ALWAYS 6 legs; the literals stable.
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_cge(&order, i, i + 1, i + 2);
        let legs = order.borrow();
        assert_eq!(legs.len(), 6, "iteration {i}");
        assert_eq!(*legs, ref_cge(i, i + 1, i + 2), "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles — the legs carry them verbatim.
    let order = RefCell::new(Vec::new());
    run_cge(&order, u64::MAX, u64::MAX, u64::MAX);
    let legs = order.borrow();
    assert_eq!(
        legs[0],
        format!("closest:{}:.browserSidebarContainer", u64::MAX)
    );
    assert_eq!(legs[5], format!("classAdd:{}:zen-glance-overlay", u64::MAX));
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    run_cge(&zero, 0, 0, 0);
    assert_eq!(zero.borrow().len(), 6);
}
