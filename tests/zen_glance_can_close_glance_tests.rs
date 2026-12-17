// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#canCloseGlance(onTabClose)` —
// `src/zen/glance/ZenGlanceManager.mjs:1123` (Q1254 — size 8): the
// blocked-legs || chain negation over four manager fields. Citation:
// ZenGlanceManager.mjs:1123 — the queue row Q1254 (own line, exact,
// no range). Pins from probe b201_probe.js P1 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::can_close_glance;

/// The IN-TEST reference — an independent blocked-chain model.
fn ref_can_close(
    animating: bool,
    current_browser: Option<u64>,
    animating_open: bool,
    during_opening: bool,
    on_tab_close: bool,
) -> bool {
    // JS: !((animating && !onTabClose) || !currentBrowser ||
    //      (animatingOpen && !onTabClose) || duringOpening)
    let blocked = (animating && !on_tab_close)
        || current_browser.is_none()
        || (animating_open && !on_tab_close)
        || during_opening;
    !blocked
}

#[test]
fn unit_idle_allows_close() {
    // P1: nothing animating, a browser present, not opening — the
    // chain is falsy → the negation is TRUE (close allowed).
    assert!(can_close_glance(false, Some(1), false, false, false));
}

#[test]
fn unit_animating_blocks_unless_on_tab_close() {
    // P1: _animating true + onTabClose false → blocked; onTabClose
    // true → the && leg is falsy → allowed.
    assert!(!can_close_glance(true, Some(1), false, false, false));
    assert!(can_close_glance(true, Some(1), false, false, true));
}

#[test]
fn unit_absent_browser_blocks_unconditionally() {
    // P1: !currentBrowser — even onTabClose true cannot un-block.
    assert!(!can_close_glance(false, None, false, false, true));
    assert!(!can_close_glance(true, None, true, true, true));
}

#[test]
fn unit_animating_open_blocks_unless_on_tab_close() {
    // P1: animatingOpen mirrors the _animating leg.
    assert!(!can_close_glance(false, Some(1), true, false, false));
    assert!(can_close_glance(false, Some(1), true, false, true));
}

#[test]
fn unit_during_opening_blocks_unconditionally() {
    // P1: #duringOpening true → blocked even with onTabClose true.
    assert!(!can_close_glance(false, Some(1), false, true, true));
}

#[test]
fn unit_security_extreme_handles_no_panic() {
    // Security pin: extreme browser handles never panic (the port
    // performs pure boolean logic).
    assert!(!can_close_glance(false, None, false, false, false));
    assert!(can_close_glance(false, Some(u64::MAX), false, false, false));
}

#[test]
fn family_pair_gate_shape_manager_fields() {
    // Family pin: the manager-field gate family — the B199
    // _should_change_to_tab gate and this port both reduce boolean
    // logic over host-resolved fields; this port's distinct shape:
    // the NEGATION of a four-leg || chain (witnessed by the idle
    // case inverting).
    let idle = can_close_glance(false, Some(1), false, false, false);
    assert!(idle);
    let gated = rewritten_rust::zen::spaces::_should_change_to_tab(true, false, |_| true);
    assert!(!gated); // pinned true + pending -> blocked (mirror shape)
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every field combination matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let animating = i % 3 == 0;
        let current_browser = if i % 5 == 0 { None } else { Some(i as u64) };
        let animating_open = i % 7 == 0;
        let during_opening = i % 11 == 0;
        let on_tab_close = i % 2 == 0;
        let expect = ref_can_close(
            animating,
            current_browser,
            animating_open,
            during_opening,
            on_tab_close,
        );
        let actual = can_close_glance(
            animating,
            current_browser,
            animating_open,
            during_opening,
            on_tab_close,
        );
        assert_eq!(actual, expect, "case {i}");
    }
}
