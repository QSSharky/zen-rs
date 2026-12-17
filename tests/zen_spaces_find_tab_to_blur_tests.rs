// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `findTabToBlur(tab)` —
// `src/zen/spaces/ZenSpaceManager.mjs:3314` (Q2770 — size 9): the
// ||-chain short-circuit over (tab presence, _shouldChangeToTab,
// gBrowser.tabs.includes) + the _emptyTab fallback. Citation:
// ZenSpaceManager.mjs:3314 — the queue row Q2770 (own line, exact,
// no range). Pins from probe b200_probe.js P4 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::find_tab_to_blur;
use std::cell::Cell;

/// The IN-TEST reference — an independent ||-chain model.
fn ref_find(
    tab: Option<u64>,
    should_change: bool,
    contains: bool,
    empty_tab: Option<u64>,
    seam_calls: &mut usize,
) -> Option<u64> {
    // JS: (!tab || !this._shouldChangeToTab(tab) || !includes) && _emptyTab
    let needs_empty = match tab {
        None => {
            // the absent tab alone — NO seams run (|| short-circuit)
            true
        }
        Some(_) => {
            *seam_calls += 1; // shouldChange always runs for a present tab
            if !should_change {
                true // the second leg truthy — includes skipped
            } else {
                *seam_calls += 1;
                !contains
            }
        }
    };
    if needs_empty && empty_tab.is_some() {
        return empty_tab;
    }
    tab
}

#[test]
fn unit_absent_tab_returns_empty_without_seams() {
    // P4: tab absent — the || chain short-circuits at the FIRST leg:
    // NEITHER seam runs; the empty tab (when present) is returned.
    let calls = Cell::new(0);
    let out = find_tab_to_blur(
        None,
        |_| {
            calls.set(calls.get() + 1);
            true
        },
        |_| {
            calls.set(calls.get() + 1);
            true
        },
        Some(9),
    );
    assert_eq!(calls.get(), 0);
    assert_eq!(out, Some(9));
}

#[test]
fn unit_absent_tab_no_empty_returns_none() {
    // tab absent + _emptyTab falsy (None) — the && right leg keeps
    // the original (None).
    let out = find_tab_to_blur(None, |_| true, |_| true, None);
    assert_eq!(out, None);
}

#[test]
fn unit_should_change_false_shortcircuit_includes() {
    // P4: shouldChange false — the SECOND leg truthy short-circuits:
    // the includes seam does NOT run; the empty tab is returned.
    let includes_calls = Cell::new(0);
    let out = find_tab_to_blur(
        Some(5),
        |_| false,
        |_| {
            includes_calls.set(includes_calls.get() + 1);
            true
        },
        Some(9),
    );
    assert_eq!(includes_calls.get(), 0);
    assert_eq!(out, Some(9));
}

#[test]
fn unit_includes_true_returns_tab() {
    // P4: shouldChange true + includes true — the whole || chain is
    // falsy — the input tab is returned.
    let out = find_tab_to_blur(Some(5), |_| true, |_| true, Some(9));
    assert_eq!(out, Some(5));
}

#[test]
fn unit_includes_false_with_empty_returns_empty() {
    // shouldChange true + includes false — the third leg truthy;
    // _emptyTab present -> the empty tab.
    let out = find_tab_to_blur(Some(5), |_| true, |_| false, Some(9));
    assert_eq!(out, Some(9));
}

#[test]
fn unit_includes_false_no_empty_returns_tab() {
    // P4: the && right leg falsy (_emptyTab None) — the original
    // tab survives even when the || chain is truthy.
    let out = find_tab_to_blur(Some(5), |_| true, |_| false, None);
    assert_eq!(out, Some(5));
}

#[test]
fn unit_security_extreme_handles_no_panic() {
    // Security pin: extreme handles (0 / u64::MAX) never panic.
    assert_eq!(
        find_tab_to_blur(Some(u64::MAX), |_| true, |_| true, None),
        Some(u64::MAX)
    );
    assert_eq!(
        find_tab_to_blur(Some(0), |_| false, |_| true, Some(0)),
        Some(0)
    );
}

#[test]
fn family_pair_should_change_to_tab_seam() {
    // Family pin (B199 — _should_change_to_tab Q2744): the
    // shouldChange seam RECEIVES the B199 port's shape — the real
    // _should_change_to_tab gate feeds this port's chain (witnessed
    // by wiring the actual port as the seam source).
    let real_gate = |tab: u64| {
        rewritten_rust::zen::spaces::_should_change_to_tab(
            false, // pinned false -> the gate is true (no pending)
            false, // closing false
            |_| true,
        )
    };
    // the gate says "change" -> includes decides:
    let out = find_tab_to_blur(Some(42), real_gate, |_| false, Some(9));
    assert_eq!(out, Some(9)); // includes false -> empty tab
    let out2 = find_tab_to_blur(Some(42), real_gate, |_| true, Some(9));
    assert_eq!(out2, Some(42)); // includes true -> the tab
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every (tab, gate, includes, empty) shape
    // matches the independent reference — stable answers, no drift.
    for i in 0..1000 {
        let tab = if i % 4 == 0 { None } else { Some(i as u64) };
        let should_change = i % 2 == 0;
        let contains = i % 5 != 0;
        let empty_tab = if i % 7 == 0 { None } else { Some(99) };
        let mut expect_calls = 0;
        let expect = ref_find(tab, should_change, contains, empty_tab, &mut expect_calls);
        let calls = Cell::new(0);
        let actual = find_tab_to_blur(
            tab,
            |_| {
                calls.set(calls.get() + 1);
                should_change
            },
            |_| {
                calls.set(calls.get() + 1);
                contains
            },
            empty_tab,
        );
        assert_eq!(actual, expect, "case {i}");
        assert_eq!(calls.get(), expect_calls, "case {i} calls");
    }
}
