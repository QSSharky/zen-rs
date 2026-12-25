// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `checkIfTabIsBoosted()` —
// `src/zen/urlbar/ZenSiteDataPanel.sys.mjs:138` (Q3049 — the
// boosting-attribute updater of the boost-state trio; the name is
// UNIQUE on the original side — the name-match confirms the row).
// Siblings `observe` (Q3047, :122) and `#getCurrentDomain` (Q3048,
// :130) are covered by their own binaries.
// Citations: ZenSiteDataPanel.sys.mjs:138 — the queue row Q3049
// (own line, exact, no range). Pins from probe b210_probe.js P3
// (Node host-language reimplementation; NOT original-code runs).
// Complexity 13 ≤ 20 — the floor-7 test set (the GOAL §3 rule) +
// the exclusivity-invariant witness C10.
use rewritten_rust::zen::urlbar::check_if_tab_is_boosted;

// P3.1: boosted -> SET only (the if/else exclusivity, :141-145).
#[test]
fn c1_boosted_sets_only() {
    let out = check_if_tab_is_boosted(Some("a.com"), |_| true, "closed");
    assert!(out.set_boosting);
    assert!(!out.remove_boosting);
}

// P3.2: not boosted -> REMOVE only (the exclusive pair).
#[test]
fn c2_not_boosted_removes_only() {
    let out = check_if_tab_is_boosted(Some("a.com"), |_| false, "closed");
    assert!(!out.set_boosting);
    assert!(out.remove_boosting);
}

// P3.3: the domain rides to the leg exactly as the internal
// delegation computed it (:139 — get_current_domain passthrough).
#[test]
fn c3_domain_rides_to_the_leg() {
    let mut seen: Vec<String> = Vec::new();
    check_if_tab_is_boosted(
        Some("a.com"),
        |d| {
            seen.push(d.to_string());
            false
        },
        "closed",
    );
    assert_eq!(seen, ["a.com"]);
}

// P3.4: the exception path — the EMPTY domain flows into the leg
// WITHOUT a guard (the original does not guard the empty domain —
// QUIRK recorded, probe P3.4).
#[test]
fn c4_exception_empty_domain_flows_to_leg() {
    let mut seen: Vec<String> = Vec::new();
    check_if_tab_is_boosted(
        None,
        |d| {
            seen.push(d.to_string());
            false
        },
        "closed",
    );
    assert_eq!(seen, [""]);
}

// P3.5: panel state "open" (STRICT) -> the reflow leg fires.
#[test]
fn c5_open_state_reflows() {
    let out = check_if_tab_is_boosted(Some("a.com"), |_| false, "open");
    assert!(out.reflow_forced);
}

// P3.6: non-open states -> no reflow (the :147 gate).
#[test]
fn c6_non_open_states_no_reflow() {
    for state in ["closed", "", "opening", "hidden"] {
        let out = check_if_tab_is_boosted(Some("a.com"), |_| false, state);
        assert!(!out.reflow_forced, "state {state:?} must not reflow");
    }
}

// P3.7: the STRICT === — case variants do NOT match.
#[test]
fn c7_case_variants_no_reflow() {
    for state in ["Open", "OPEN", "oPen"] {
        let out = check_if_tab_is_boosted(Some("a.com"), |_| false, state);
        assert!(!out.reflow_forced, "state {state:?} must not reflow");
    }
}

// P3.8: the trailing space does NOT match (strict equality).
#[test]
fn c8_trailing_space_no_reflow() {
    let out = check_if_tab_is_boosted(Some("a.com"), |_| false, "open ");
    assert!(!out.reflow_forced);
}

// P3.9: the combos — boosted+open = {set, reflow}; not-boosted+open
// = {remove, reflow} (the :146 reflow rides BOTH branches).
#[test]
fn c9_combos() {
    let a = check_if_tab_is_boosted(Some("a.com"), |_| true, "open");
    assert!(a.set_boosting && !a.remove_boosting && a.reflow_forced);
    let b = check_if_tab_is_boosted(Some("a.com"), |_| false, "open");
    assert!(!b.set_boosting && b.remove_boosting && b.reflow_forced);
}

// P3.10: the exclusivity invariant — set XOR remove in EVERY
// scenario (the if/else answers EXACTLY ONE flag, probe P3.11).
#[test]
fn c10_set_xor_remove_always() {
    let scenarios: [(Option<&str>, bool, &str); 4] = [
        (Some("a.com"), true, "open"),
        (Some("a.com"), true, "closed"),
        (None, false, "open"),
        (None, true, ""),
    ];
    for (host_read, boosted, state) in scenarios {
        let out = check_if_tab_is_boosted(host_read, |_| boosted, state);
        assert_ne!(
            out.set_boosting, out.remove_boosting,
            "scenario must answer exactly one flag"
        );
    }
}
