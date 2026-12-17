// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `_shouldChangeToTab(aTab)` —
// `src/zen/spaces/ZenSpaceManager.mjs:2593` (Q2744 — size 3):
// `!(aTab?.pinned && aTab?.hasAttribute("pending")) && !aTab?.closing`
// — the && short-circuit + the VERBATIM "pending" literal. The
// optional chains resolve host-side (absent tab → falsy legs).
// Citation: ZenSpaceManager.mjs:2593 — the queue row Q2744 (own
// line, exact, no range). Pins from probe b199_probe.js P1 (Node
// v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::_should_change_to_tab;
use std::cell::Cell;

/// The IN-TEST reference — an independent short-circuit model.
fn ref_should_change(pinned: bool, closing: bool, pending: bool) -> (bool, usize) {
    // JS: !(aTab?.pinned && aTab?.hasAttribute("pending")) && !aTab?.closing
    let mut attr_calls = 0;
    let pending_attr = if pinned {
        attr_calls += 1;
        pending
    } else {
        false // the && short-circuits — the seam NEVER runs
    };
    let result = !pending_attr && !closing;
    (result, attr_calls)
}

#[test]
fn unit_both_falsy_true_and_shortcircuit() {
    // P1: pinned false — the hasAttribute seam NEVER runs (&&
    // short-circuit); closing false → the result is true.
    let calls = Cell::new(0);
    let out = _should_change_to_tab(false, false, |_| {
        calls.set(calls.get() + 1);
        true
    });
    assert!(out);
    assert_eq!(calls.get(), 0);
}

#[test]
fn unit_pending_blocks() {
    // P1: pinned true + pending true → !(true) = false.
    let out = _should_change_to_tab(true, false, |_| true);
    assert!(!out);
}

#[test]
fn unit_pending_false_passes() {
    // pinned true + pending false → !(true && false) = true.
    let out = _should_change_to_tab(true, false, |_| false);
    assert!(out);
}

#[test]
fn unit_closing_blocks() {
    // P1: closing true → !closing = false (regardless of pinned).
    assert!(!_should_change_to_tab(false, true, |_| true));
    assert!(!_should_change_to_tab(true, true, |_| true));
    assert!(!_should_change_to_tab(true, true, |_| false));
}

#[test]
fn unit_literal_pending_verbatim() {
    // The VERBATIM attribute name "pending" reaches the seam.
    let seen = std::cell::RefCell::new(String::new());
    _should_change_to_tab(true, false, |name| {
        *seen.borrow_mut() = name.to_string();
        false
    });
    assert_eq!(*seen.borrow(), "pending");
}

#[test]
fn unit_attribute_never_called_when_pinned_false() {
    // The short-circuit witness, explicitly: pinned false → the
    // seam runs ZERO times even when closing would matter.
    let calls = Cell::new(0);
    let out = _should_change_to_tab(false, true, |_| {
        calls.set(calls.get() + 1);
        false
    });
    assert_eq!(calls.get(), 0);
    assert!(!out); // closing still blocks
}

#[test]
fn family_gate_family_manager_getters() {
    // Family pin: the manager_getters boolean-gate family —
    // should_animate_essentials / should_show_containers /
    // should_close_window coexist with this port; all are pure
    // gates over host-wired seams (witnessed by the module's flat
    // re-exports). This port's distinct shape: the &&-short-circuit
    // protects a SEAM call (not just a pref read).
    let out = _should_change_to_tab(true, false, |_| false);
    assert!(out);
    // the sibling gates are reachable at the flat level:
    let _ = rewritten_rust::zen::spaces::should_close_window(false, |_| false, false, false);
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every (pinned, closing, pending) shape matches
    // the independent reference — stable answers, no drift.
    for i in 0..1000 {
        let pinned = i % 3 == 0;
        let closing = i % 5 == 0;
        let pending = i % 7 == 0;
        let (expect_out, expect_calls) = ref_should_change(pinned, closing, pending);
        let calls = Cell::new(0);
        let actual = _should_change_to_tab(pinned, closing, |_| {
            calls.set(calls.get() + 1);
            pending
        });
        assert_eq!(actual, expect_out, "case {i}");
        assert_eq!(calls.get(), expect_calls, "case {i} calls");
    }
}
