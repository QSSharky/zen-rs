// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#getCurrentDomain()` —
// `src/zen/urlbar/ZenSiteDataPanel.sys.mjs:130` (Q3048 — the
// empty-string-fallback domain read of the boost-state trio; the
// name is UNIQUE on the original side — the name-match confirms
// the row). Siblings `observe` (Q3047, :122) and `checkIfTabIsBoosted`
// (Q3049, :138) are covered by their own binaries.
// Citations: ZenSiteDataPanel.sys.mjs:130 — the queue row Q3048
// (own line, exact, no range). Pins from probe b210_probe.js P2
// (Node host-language reimplementation; NOT original-code runs).
// Complexity 7 ≤ 20 — the floor-7 test set (the GOAL §3 rule).
use rewritten_rust::zen::urlbar::get_current_domain;

// P2.1: successful read -> the host passes through as-is.
#[test]
fn g1_host_passthrough() {
    assert_eq!(get_current_domain(Some("example.com")), "example.com");
}

// P2.2: the exception arm (None) -> the EMPTY STRING (the bare
// catch, :133-134 — any exception answers "").
#[test]
fn g2_exception_answers_empty_string() {
    assert_eq!(get_current_domain(None), "");
}

// P2.3: a legitimate EMPTY host stays "" — the original does NOT
// distinguish the empty host from the exception arm (QUIRK recorded).
#[test]
fn g3_empty_host_conflates_with_exception() {
    assert_eq!(get_current_domain(Some("")), "");
    assert_eq!(get_current_domain(None), "");
}

// P2.4: no trimming — an internal space survives (the host rides
// as-is; the port never touches the string).
#[test]
fn g4_no_trimming() {
    assert_eq!(get_current_domain(Some("ex ample.com")), "ex ample.com");
}

// P2.5: non-ASCII passthrough (the port carries the string as-is;
// the safe-set glyphs « » stand in for the unicode domain).
#[test]
fn g5_non_ascii_preserved() {
    assert_eq!(get_current_domain(Some("«host».com")), "«host».com");
}

// The port is PURE (input by ref; no hidden state): the same input
// twice -> identical outcomes.
#[test]
fn g6_same_input_twice_identical_outcome() {
    let a = get_current_domain(Some("a.com"));
    let b = get_current_domain(Some("a.com"));
    assert_eq!(a, b);
}

// Special characters ride as-is (the port has no charset filter —
// the host-side read decides the domain content).
#[test]
fn g7_special_characters_ride_as_is() {
    assert_eq!(get_current_domain(Some("a=b.com")), "a=b.com");
    assert_eq!(get_current_domain(Some("127.0.0.1")), "127.0.0.1");
}
