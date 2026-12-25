// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#initUnifiedPanel()` —
// `src/zen/urlbar/ZenSiteDataPanel.sys.mjs:226` (Q3055 — the
// unified-panel half of the panel-init pair; the name is UNIQUE on
// the original side — the name-match confirms the row). The sibling
// `#initExtensionsPanel` (Q3054, :214) is covered by
// zen_urlbar_site_data_panel_init_extensions_panel_tests.rs.
// Citations: ZenSiteDataPanel.sys.mjs:226 — the queue row Q3055
// (own line, exact, no range). Pins from probe b211_probe.js P1
// (Node host-language reimplementation; NOT original-code runs).
// Complexity 5 ≤ 20 — the floor-7 test set (the GOAL §3 rule).
use rewritten_rust::zen::urlbar::init_unified_panel;

// U1: the leg receives the handle (:228 — initializePanel(panel)).
#[test]
fn u1_leg_receives_the_handle() {
    let mut seen: Vec<u64> = Vec::new();
    init_unified_panel(111, |h| seen.push(h));
    assert_eq!(seen, [111]);
}

// U2: the passthrough return == the input handle (:229 — return panel).
#[test]
fn u2_passthrough_return() {
    assert_eq!(init_unified_panel(222, |_| {}), 222);
}

// U3: handle 0 STILL fires the leg — the NO-null-guard totality
// (the original calls initializePanel even when the lookup missed).
#[test]
fn u3_handle_zero_fires_totality() {
    let mut fired = 0;
    init_unified_panel(0, |_| fired += 1);
    assert_eq!(fired, 1);
}

// U4: the exact handle rides to the leg (777).
#[test]
fn u4_exact_handle_passthrough() {
    let mut seen: Vec<u64> = Vec::new();
    init_unified_panel(777, |h| seen.push(h));
    assert_eq!(seen, [777]);
}

// U5: the leg fires EXACTLY once (no doubling — the single :228 call).
#[test]
fn u5_leg_fires_exactly_once() {
    let mut fired = 0;
    init_unified_panel(1, |_| fired += 1);
    assert_eq!(fired, 1);
}

// The port is PURE (no hidden state): the same input twice ->
// identical outcomes.
#[test]
fn u6_same_input_twice_identical_outcome() {
    let a = init_unified_panel(5, |_| {});
    let b = init_unified_panel(5, |_| {});
    assert_eq!(a, b);
}

// Different handles stay independent (the port carries no state).
#[test]
fn u7_handles_are_independent() {
    let mut seen: Vec<u64> = Vec::new();
    init_unified_panel(111, |h| seen.push(h));
    init_unified_panel(999, |h| seen.push(h));
    assert_eq!(seen, [111, 999]);
}
