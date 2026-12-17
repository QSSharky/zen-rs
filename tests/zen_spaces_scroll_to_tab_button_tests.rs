// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get #scrollToTabButton()` —
// `src/zen/spaces/ZenSpace.mjs:424` (Q2544): the memoized
// scroll-to-tab button query (`??=` semantics). Pins from probe
// b124_probe.js P5/P7/P8 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::scroll_to_tab_button;

const SELECTOR: &str = ".zen-workspace-scroll-to-tab";

#[test]
fn unit_cached_non_nullish_short_circuits() {
    // P5a: a cached element is returned AS-IS; the query NEVER
    // fires (the ??= short-circuit).
    let fired = std::cell::Cell::new(false);
    let got = scroll_to_tab_button(Some(5), |_| {
        fired.set(true);
        Some(6)
    });
    assert_eq!(got, Some(5));
    assert!(!fired.get());
}

#[test]
fn unit_cached_none_queries() {
    // P5b: nullish cache — the ??= queries with the VERBATIM
    // class-selector (dot prefix).
    let mut seen = String::new();
    let got = scroll_to_tab_button(None, |sel| {
        seen = sel.to_string();
        Some(8)
    });
    assert_eq!(got, Some(8));
    assert_eq!(seen, SELECTOR);
}

#[test]
fn unit_null_result_cached_but_nullish() {
    // P5c/P5d — THE QUIRK: a null query result is assigned back
    // (host-side) but stays nullish, so EVERY subsequent call
    // re-queries until an element is found.
    let calls = std::cell::Cell::new(0_usize);
    let mut last = None;
    for _ in 0..3 {
        last = scroll_to_tab_button(last, |_| {
            calls.set(calls.get() + 1);
            None
        });
    }
    assert_eq!(calls.get(), 3);
    assert_eq!(last, None);
}

#[test]
fn unit_found_after_nullish_sticks() {
    // Once an element IS found, the next call short-circuits
    // (the memo finally holds a non-nullish value).
    let calls = std::cell::Cell::new(0_usize);
    let mut cache = None;
    for _ in 0..3 {
        cache = scroll_to_tab_button(cache, |_| {
            calls.set(calls.get() + 1);
            Some(11)
        });
    }
    assert_eq!(cache, Some(11));
    // Query fired ONCE (first call); the two later calls
    // short-circuited.
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_selector_verbatim_class_dot() {
    // The selector — VERBATIM class-selector WITH the dot
    // (contrast the Q2543 id-selector hash).
    let mut seen = String::new();
    scroll_to_tab_button(None, |sel| {
        seen = sel.to_string();
        None
    });
    assert_eq!(seen, ".zen-workspace-scroll-to-tab");
    assert!(seen.starts_with('.'));
    assert!(!seen.starts_with('#'));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference (ZenSpace.mjs:425-428): ??= semantics
    // modeled explicitly — non-nullish returns as-is, nullish
    // queries.
    let reference = |cached: Option<u64>, query: &dyn Fn(&str) -> Option<u64>| -> Option<u64> {
        match cached {
            Some(element) => Some(element),
            None => query(".zen-workspace-scroll-to-tab"),
        }
    };
    for cached in [None, Some(4_u64)] {
        let got = scroll_to_tab_button(cached, |sel| {
            assert_eq!(sel, ".zen-workspace-scroll-to-tab");
            Some(99)
        });
        let expected = reference(cached, &|_| Some(99));
        assert_eq!(got, expected, "cached={cached:?}");
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the nullish/non-nullish legs stay
    // observationally identical per cache state.
    for i in 0..1000 {
        let cached = if i % 2 == 0 { None } else { Some(1_u64) };
        let got = scroll_to_tab_button(cached, |_| Some(2));
        let expected = match cached {
            Some(element) => Some(element),
            None => Some(2),
        };
        assert_eq!(got, expected, "i={i}");
    }
}

#[test]
fn security_no_surface() {
    // The selector is FIXED in the port; the cache and the result
    // are inert u64 handles — no interpretation surface.
    let mut seen = String::new();
    scroll_to_tab_button(None, |sel| {
        seen = sel.to_string();
        None
    });
    assert_eq!(seen, SELECTOR);
    assert!(!seen.contains("//"));
    assert!(!seen.contains("<"));
}
