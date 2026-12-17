// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onFullscreenEntered(event)` —
// `src/zen/glance/ZenGlanceManager.mjs:1667` (Q1278 — size 11):
// the browser-FALSY guard (None → ZERO legs) + the STRICT target
// equality + the fullyOpenGlance delegation — 0/1 legs. The
// PUBLIC method (no `#`; the host binds it at :59). Citation:
// ZenGlanceManager.mjs:1667 — the queue row Q1278 (own line,
// exact, no range). Pins from probe b219_probe.js P5 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::on_fullscreen_entered;
use std::cell::RefCell;

/// The IN-TEST reference — the match decision.
fn ref_ofe(event_target: u64, browser: Option<u64>) -> bool {
    match browser {
        Some(b) => event_target == b,
        None => false,
    }
}

fn run_ofe(order: &RefCell<Vec<String>>, event_target: u64, browser: Option<u64>) {
    on_fullscreen_entered(event_target, browser, || {
        order.borrow_mut().push("fullyOpenGlance".to_string())
    });
}

#[test]
fn unit_reference_match() {
    // P5: the match (browser present + target === browser) →
    // fullyOpenGlance; the reference agrees.
    assert!(ref_ofe(44, Some(44)));
    assert!(!ref_ofe(55, Some(44)));
    assert!(!ref_ofe(44, None));
    let order = RefCell::new(Vec::new());
    run_ofe(&order, 44, Some(44));
    assert_eq!(*order.borrow(), vec!["fullyOpenGlance"]);
}

#[test]
fn order_match_one_leg() {
    // P5: the match path — EXACTLY 1 leg (the fullyOpenGlance
    // delegation).
    let order = RefCell::new(Vec::new());
    run_ofe(&order, 44, Some(44));
    assert_eq!(order.borrow().len(), 1);
    assert_eq!(order.borrow()[0], "fullyOpenGlance");
}

#[test]
fn browser_falsy_guard_zero_legs() {
    // P5: the browser-None guard → ZERO legs (the equality NEVER
    // runs — the B215 optional-chain shape).
    let order = RefCell::new(Vec::new());
    run_ofe(&order, 44, None);
    assert!(order.borrow().is_empty());
    // Even a matching target does NOT fire without the browser.
    let order2 = RefCell::new(Vec::new());
    run_ofe(&order2, u64::MAX, None);
    assert!(order2.borrow().is_empty());
}

#[test]
fn target_strict_equality() {
    // P5: the target mismatch → silent (the STRICT reference
    // equality).
    let order = RefCell::new(Vec::new());
    run_ofe(&order, 55, Some(44));
    assert!(order.borrow().is_empty());
    // The reversed pair — also silent.
    let reversed = RefCell::new(Vec::new());
    run_ofe(&reversed, 44, Some(55));
    assert!(reversed.borrow().is_empty());
}

#[test]
fn no_side_effects_on_miss() {
    // P5: the miss paths — ZERO legs (the guard + the equality
    // have no side effects).
    for (target, browser) in [(1u64, Some(2)), (u64::MAX, Some(0)), (0, Some(u64::MAX))] {
        let order = RefCell::new(Vec::new());
        run_ofe(&order, target, browser);
        assert!(order.borrow().is_empty(), "handles {target}/{browser:?}");
    }
}

#[test]
fn delegation_exactly_once() {
    // P5: the fullyOpenGlance delegation fires EXACTLY ONCE on
    // the match (the host wires the full-open side).
    let calls = RefCell::new(0u32);
    on_fullscreen_entered(44, Some(44), || *calls.borrow_mut() += 1);
    assert_eq!(*calls.borrow(), 1);
    // The miss — ZERO calls.
    on_fullscreen_entered(55, Some(44), || *calls.borrow_mut() += 1);
    assert_eq!(*calls.borrow(), 1);
}

#[test]
fn family_tab_close_mirror() {
    // The family pin: onFullscreenEntered MIRRORS onTabClose —
    // both are STRICT target filters with a delegation (the B219
    // event-filter pair; the B217 on_end sibling shape). The
    // DIFFERENCE: the fullscreen filter has the browser-FALSY
    // guard (the tab filter does not).
    let fs_order = RefCell::new(Vec::new());
    run_ofe(&fs_order, 44, Some(44));
    let tab_order = RefCell::new(Vec::new());
    rewritten_rust::zen::glance::on_tab_close(44, 44, |_| {
        tab_order.borrow_mut().push("closeGlance:true".to_string())
    });
    assert_eq!(fs_order.borrow()[0], "fullyOpenGlance");
    assert_eq!(tab_order.borrow()[0], "closeGlance:true");
    // The guard corner: fullscreen WITHOUT browser — silent; the
    // tab filter has no such guard (handles always present).
    let guard = RefCell::new(Vec::new());
    run_ofe(&guard, 44, None);
    assert!(guard.borrow().is_empty());
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the match ALWAYS fires; the guard + the
    // miss NEVER (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_ofe(&order, i, Some(i));
        assert_eq!(order.borrow().len(), 1, "iteration {i}");
        let miss = RefCell::new(Vec::new());
        run_ofe(&miss, i, Some(i + 1));
        assert!(miss.borrow().is_empty(), "iteration {i}");
        let guard = RefCell::new(Vec::new());
        run_ofe(&guard, i, None);
        assert!(guard.borrow().is_empty(), "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles — the equality corners (MAX === MAX
    // matches; MAX vs MAX-1 silent; None guard).
    let order = RefCell::new(Vec::new());
    run_ofe(&order, u64::MAX, Some(u64::MAX));
    assert_eq!(order.borrow().len(), 1);
    let miss = RefCell::new(Vec::new());
    run_ofe(&miss, u64::MAX, Some(u64::MAX - 1));
    assert!(miss.borrow().is_empty());
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    run_ofe(&zero, 0, Some(0));
    assert_eq!(zero.borrow().len(), 1);
}
