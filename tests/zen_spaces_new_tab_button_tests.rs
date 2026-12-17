// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get newTabButton()` —
// `src/zen/spaces/ZenSpace.mjs:420` (Q2543): the new-tab button
// query (`this.querySelector("#tabs-newtab-button")`). Pins from
// probe b124_probe.js P4/P7/P8 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::new_tab_button;

const SELECTOR: &str = "#tabs-newtab-button";

#[test]
fn unit_selector_verbatim_reaches_seam() {
    // P4a/P4b: the id-selector WITH the hash prefix, exact.
    let mut seen = String::new();
    new_tab_button(|sel| {
        seen = sel.to_string();
        Some(7)
    });
    assert_eq!(seen, SELECTOR);
    assert_eq!(seen, "#tabs-newtab-button");
}

#[test]
fn unit_element_found() {
    // A matched element handle passes through.
    assert_eq!(new_tab_button(|_| Some(42)), Some(42));
}

#[test]
fn unit_no_match_none() {
    // No match — None (the query result, NOT a synthesized
    // placeholder element).
    assert_eq!(new_tab_button(|_| None), None);
}

#[test]
fn unit_seam_fires_exactly_once() {
    // EXACTLY one query per getter call (no memoization here —
    // contrast the Q2544 sibling).
    let calls = std::cell::Cell::new(0_usize);
    new_tab_button(|_| {
        calls.set(calls.get() + 1);
        None
    });
    assert_eq!(calls.get(), 1);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference (ZenSpace.mjs:421): the literal
    // selector passed to a query seam, result as-is.
    let reference = |query_selector: &dyn Fn(&str) -> Option<u64>| -> Option<u64> {
        query_selector("#tabs-newtab-button")
    };
    for handle in [None, Some(1_u64), Some(u64::MAX)] {
        assert_eq!(new_tab_button(|_| handle), reference(&|_| handle));
    }
}

#[test]
fn family_sibling_scroll_to_tab_button_shape() {
    // The Q2544 sibling getter shares the query-seam shape but a
    // DIFFERENT selector (class-selector with dot) and the ??=
    // memoization: a cached Some short-circuits the query entirely.
    use rewritten_rust::zen::spaces::scroll_to_tab_button;
    let fired = std::cell::Cell::new(false);
    let got = scroll_to_tab_button(Some(3), |_| {
        fired.set(true);
        Some(9)
    });
    assert_eq!(got, Some(3));
    assert!(!fired.get());
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the selector is invariant, the result follows
    // the seam.
    for i in 0..1000 {
        let handle = if i % 5 == 0 { None } else { Some(i as u64) };
        let mut seen = String::new();
        let got = new_tab_button(|sel| {
            seen = sel.to_string();
            handle
        });
        assert_eq!(got, handle, "i={i}");
        assert_eq!(seen, SELECTOR, "i={i}");
    }
}

#[test]
fn security_no_surface() {
    // The selector is a FIXED literal in the port — the seam can
    // only observe it, never alter it; the result is inert data.
    let mut seen = String::new();
    new_tab_button(|sel| {
        seen = sel.to_string();
        None
    });
    assert!(!seen.contains(';'));
    assert!(!seen.contains('<'));
    assert!(!seen.contains("//"));
    assert_eq!(seen, "#tabs-newtab-button");
}
