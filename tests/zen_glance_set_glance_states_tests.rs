// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#setGlanceStates()` —
// `src/zen/glance/ZenGlanceManager.mjs:1497` (Q1271 — size 9):
// the TWO parent linkedBrowser flags + the TWO browser flags +
// the «zen-glance-selected» attr + the fillOverlay delegation +
// the _visuallySelected leg — 7 legs. Citation:
// ZenGlanceManager.mjs:1497 — the queue row Q1271 (own line,
// exact, no range). Pins from probe b219_probe.js P1 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::set_glance_states;
use std::cell::RefCell;

/// The IN-TEST reference — the 7-leg sequence.
fn ref_sgs(parent_tab: u64, browser: u64) -> Vec<String> {
    vec![
        format!("setFlag:{parent_tab}:zenModeActive:true"),
        format!("setFlag:{parent_tab}:docShellIsActive:true"),
        format!("setFlag:{browser}:zenModeActive:true"),
        format!("setFlag:{browser}:docShellIsActive:true"),
        format!("setAttribute:{browser}:zen-glance-selected:true"),
        format!("fillOverlay:{browser}"),
        format!("setVisuallySelected:{parent_tab}:true"),
    ]
}

fn run_sgs(order: &RefCell<Vec<String>>, parent_tab: u64, browser: u64) {
    set_glance_states(
        parent_tab,
        browser,
        |owner, name, value| {
            order
                .borrow_mut()
                .push(format!("setFlag:{owner}:{name}:{value}"));
        },
        |owner, name, value| {
            order
                .borrow_mut()
                .push(format!("setFlag:{owner}:{name}:{value}"));
        },
        |owner, name, value| {
            order
                .borrow_mut()
                .push(format!("setAttribute:{owner}:{name}:{value}"));
        },
        |owner| order.borrow_mut().push(format!("fillOverlay:{owner}")),
        |owner, value| {
            order
                .borrow_mut()
                .push(format!("setVisuallySelected:{owner}:{value}"));
        },
    );
}

#[test]
fn unit_reference_seven_legs() {
    // P1: the reference 7-leg sequence matches the harness.
    let order = RefCell::new(Vec::new());
    run_sgs(&order, 11, 22);
    assert_eq!(*order.borrow(), ref_sgs(11, 22));
    assert_eq!(order.borrow().len(), 7);
}

#[test]
fn order_exact_sequence() {
    // P1: the EXACT order — parent flags ×2 → browser flags ×2 →
    // attr → fillOverlay → visuallySelected.
    let order = RefCell::new(Vec::new());
    run_sgs(&order, 11, 22);
    assert_eq!(
        *order.borrow(),
        vec![
            "setFlag:11:zenModeActive:true",
            "setFlag:11:docShellIsActive:true",
            "setFlag:22:zenModeActive:true",
            "setFlag:22:docShellIsActive:true",
            "setAttribute:22:zen-glance-selected:true",
            "fillOverlay:22",
            "setVisuallySelected:11:true",
        ]
    );
}

#[test]
fn verbatim_literals() {
    // P1: «zenModeActive»/«docShellIsActive»/«zen-glance-selected»
    // are VERBATIM; the flag VALUES are VERBATIM true.
    let order = RefCell::new(Vec::new());
    run_sgs(&order, 1, 2);
    let legs = order.borrow();
    assert!(legs.contains(&"setFlag:1:zenModeActive:true".to_string()));
    assert!(legs.contains(&"setFlag:1:docShellIsActive:true".to_string()));
    assert!(legs.contains(&"setAttribute:2:zen-glance-selected:true".to_string()));
    assert!(!legs.iter().any(|l| l.ends_with(":false")));
}

#[test]
fn parent_vs_browser_owner_split() {
    // P1: the parent-owned flags (×2) vs the browser-owned flags
    // (×2) — the owner handles distinguish them (the linkedBrowser
    // resolution is host-side).
    let order = RefCell::new(Vec::new());
    run_sgs(&order, 7, 8);
    let legs = order.borrow();
    // The first TWO legs are parent-owned; the NEXT TWO browser.
    assert!(legs[0].starts_with("setFlag:7:"));
    assert!(legs[1].starts_with("setFlag:7:"));
    assert!(legs[2].starts_with("setFlag:8:"));
    assert!(legs[3].starts_with("setFlag:8:"));
    assert_eq!(
        legs.iter().filter(|l| l.starts_with("setFlag:7:")).count(),
        2
    );
    assert_eq!(
        legs.iter().filter(|l| l.starts_with("setFlag:8:")).count(),
        2
    );
}

#[test]
fn fill_overlay_carries_browser() {
    // P1: the fillOverlay leg carries the CURRENT BROWSER handle
    // (not the parent tab).
    let order = RefCell::new(Vec::new());
    run_sgs(&order, 11, 22);
    let legs = order.borrow();
    assert_eq!(legs[5], "fillOverlay:22");
    assert_ne!(legs[5], "fillOverlay:11");
}

#[test]
fn flag_pair_order() {
    // P1: the flag ORDER — zenModeActive BEFORE docShellIsActive
    // (both owners).
    let order = RefCell::new(Vec::new());
    run_sgs(&order, 1, 2);
    let legs = order.borrow();
    assert_eq!(legs[0], "setFlag:1:zenModeActive:true");
    assert_eq!(legs[1], "setFlag:1:docShellIsActive:true");
    assert_eq!(legs[2], "setFlag:2:zenModeActive:true");
    assert_eq!(legs[3], "setFlag:2:docShellIsActive:true");
}

#[test]
fn literal_leg_counts() {
    // The counts: EXACTLY one attr leg + one fillOverlay leg +
    // one visuallySelected leg per call.
    let order = RefCell::new(Vec::new());
    run_sgs(&order, 5, 6);
    let legs = order.borrow();
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("setAttribute"))
            .count(),
        1
    );
    assert_eq!(
        legs.iter().filter(|l| l.starts_with("fillOverlay")).count(),
        1
    );
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("setVisuallySelected"))
            .count(),
        1
    );
}

#[test]
fn purity_x1000() {
    // 1000 iterations — ALWAYS 7 legs; the literals stable.
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_sgs(&order, i, i + 1);
        let legs = order.borrow();
        assert_eq!(legs.len(), 7, "iteration {i}");
        assert_eq!(*legs, ref_sgs(i, i + 1), "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles + zero handles.
    let order = RefCell::new(Vec::new());
    run_sgs(&order, u64::MAX, u64::MAX);
    let legs = order.borrow();
    assert_eq!(legs[0], format!("setFlag:{}:zenModeActive:true", u64::MAX));
    assert_eq!(legs[6], format!("setVisuallySelected:{}:true", u64::MAX));
    let zero = RefCell::new(Vec::new());
    run_sgs(&zero, 0, 0);
    assert_eq!(zero.borrow().len(), 7);
}
