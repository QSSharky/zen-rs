// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get maxEssentialTabs()` —
// `src/zen/tabs/ZenPinnedTabManager.mjs:139` (Q2995 — size 3): the
// ambient lazy-pref passthrough (`return
// lazy.zenTabsEssentialsMax;` — the getter definition at `:29-33`:
// pref "zen.tabs.essentials.max", default 12 — both host-side).
// Citation: ZenPinnedTabManager.mjs:139 — the queue row Q2995 (own
// line, exact, no range). Pins from probe b198_probe.js P2 (Node
// v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::tabs::max_essential_tabs;

/// The IN-TEST reference — an independent passthrough model.
fn ref_max(lazy_value: i32) -> i32 {
    // JS: return lazy.zenTabsEssentialsMax;
    lazy_value
}

#[test]
fn unit_default_lazy_value_twelve() {
    // The defineLazyPreferenceGetter default (`:32` — `12`) flows
    // through unchanged: the host resolves the lazy getter, the
    // port is the pure passthrough.
    assert_eq!(max_essential_tabs(12), 12);
}

#[test]
fn unit_passthrough_any_value() {
    // P2: every host-supplied value passes through — zero,
    // positive, negative (the JS number domain edges).
    for v in [i32::MIN, -1, 0, 1, 12, 1000, i32::MAX] {
        assert_eq!(max_essential_tabs(v), v);
    }
}

#[test]
fn unit_no_side_effects_repeatable() {
    // The port is a pure read-passthrough — repeated calls with the
    // same input give the same output (no hidden state).
    for _ in 0..10 {
        assert_eq!(max_essential_tabs(12), 12);
    }
}

#[test]
fn unit_security_extreme_values_no_panic() {
    // Security pin: extreme i32 values never panic (the passthrough
    // performs no arithmetic).
    assert_eq!(max_essential_tabs(i32::MIN), i32::MIN);
    assert_eq!(max_essential_tabs(i32::MAX), i32::MAX);
}

#[test]
fn family_pref_name_literal_host_side() {
    // Family pin: the pref name "zen.tabs.essentials.max" and the
    // default 12 (ZenPinnedTabManager.mjs:29-33) live HOST-side
    // (the lazy-getter definition); the port carries NO string
    // literals — witnessed by the signature (the only input is the
    // resolved i32). The sibling lazy readers of the module follow
    // the same split (the doc comment names the const VERBATIM).
    let resolved_by_host = 12; // what the host's lazy getter would yield
    assert_eq!(max_essential_tabs(resolved_by_host), 12);
}

#[test]
fn family_pair_expanded_sidebar_mode_shape() {
    // Family pin (Q3029 — expandedSidebarMode): the sibling getter
    // reads a DOM attribute through a seam (NOT a bare passthrough —
    // it transforms via the strict comparison); the two getters of
    // the module have distinct shapes (witnessed by both ports
    // coexisting).
    let sidebar = rewritten_rust::zen::tabs::expanded_sidebar_mode(|_| Some("true".to_string()));
    assert!(sidebar);
    assert_eq!(max_essential_tabs(12), 12);
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every input matches the independent reference —
    // stable answers, no drift.
    for i in 0..1000 {
        let v = (i as i32).wrapping_mul(7) % 100 - 50;
        assert_eq!(max_essential_tabs(v), ref_max(v), "case {i}");
    }
}
