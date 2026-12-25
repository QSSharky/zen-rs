// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `observe(subject, topic)` —
// `src/zen/urlbar/ZenSiteDataPanel.sys.mjs:122` (Q3047 — the
// observer dispatch of the boost-state trio). The name `observe`
// is COLLISIONAL (nine zen ports carry it — the canonical path is
// zen::urlbar::site_data_panel::observe; the import segment below
// IS the R4 path-selection witness, the B208 lesson).
// Citations: ZenSiteDataPanel.sys.mjs:122 — the queue row Q3047
// (own line, exact, no range). Pins from probe b210_probe.js P1
// (Node host-language reimplementation; NOT original-code runs).
// Complexity 7 ≤ 20 — the floor-7 test set (the GOAL §3 rule).
use rewritten_rust::zen::urlbar::site_data_panel::observe;

// P1.1: topic "zen-boosts-update" -> the leg fires.
#[test]
fn o1_matching_topic_fires_the_leg() {
    let mut fired = 0;
    observe(0, "zen-boosts-update", || fired += 1);
    assert_eq!(fired, 1);
}

// P1.2: the DEAD subject — 0 vs 999 identical outcome (the B226
// signature-fidelity carry: the port never reads it).
#[test]
fn o2_dead_subject_same_outcome() {
    let mut f0 = 0;
    let mut f9 = 0;
    observe(0, "zen-boosts-update", || f0 += 1);
    observe(999, "zen-boosts-update", || f9 += 1);
    assert_eq!(f0, f9);
    assert_eq!(f0, 1);
}

// P1.3: the STRICT equality — a case-differing topic does NOT match.
#[test]
fn o3_case_differing_topic_no_leg() {
    let mut fired = 0;
    observe(0, "ZEN-BOOSTS-UPDATE", || fired += 1);
    assert_eq!(fired, 0);
}

// P1.4: the trailing space does NOT match.
#[test]
fn o4_trailing_space_no_leg() {
    let mut fired = 0;
    observe(0, "zen-boosts-update ", || fired += 1);
    assert_eq!(fired, 0);
}

// P1.5: the leading space does NOT match.
#[test]
fn o5_leading_space_no_leg() {
    let mut fired = 0;
    observe(0, " zen-boosts-update", || fired += 1);
    assert_eq!(fired, 0);
}

// P1.6: unknown topics -> no leg (the switch has NO default arm —
// the fall-through is the silent no-op).
#[test]
fn o6_unknown_topics_fall_through() {
    for topic in [
        "",
        "zen-boosts",
        "zen-boosts-update2",
        "zen-boost-updates",
        "zen",
    ] {
        let mut fired = 0;
        observe(0, topic, || fired += 1);
        assert_eq!(fired, 0, "topic {topic:?} must fall through");
    }
}

// P1.7: the leg fires EXACTLY once per matching call.
#[test]
fn o7_leg_fires_exactly_once() {
    let mut fired = 0;
    observe(0, "zen-boosts-update", || fired += 1);
    observe(0, "zen-boosts-update", || fired += 1);
    assert_eq!(fired, 2); // one per call — never doubled within a call
}
