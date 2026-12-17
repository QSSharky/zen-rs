// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get #list()` —
// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:878`
// (Q1756 — size 3): `return this.querySelector(".zen-library-spaces");`
// — the VERBATIM class-selector literal + the SINGLE-element query.
// Citation: ZenLibrarySpacesSection.mjs:878 — the queue row Q1756
// (own line, exact, no range). Pins from probe b212_probe.js P5
// (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::library::list;
use std::cell::RefCell;

/// The IN-TEST reference — an independent literal model.
fn ref_list(seen: &mut Vec<String>) -> u64 {
    // JS: querySelector(".zen-library-spaces") — forward.
    seen.push(".zen-library-spaces".to_string());
    0
}

#[test]
fn unit_selector_verbatim() {
    // P5: the VERBATIM selector «.zen-library-spaces» reaches the
    // querySelector seam (class selector, dot prefix).
    let selector = RefCell::new(String::new());
    list(|s| {
        *selector.borrow_mut() = s.to_string();
        42
    });
    assert_eq!(*selector.borrow(), ".zen-library-spaces");
}

#[test]
fn unit_forward() {
    // The query result forwards unchanged.
    assert_eq!(list(|_| 42), 42);
}

#[test]
fn unit_seam_called_exactly_once() {
    // One call in — one querySelector (no caching).
    let calls = std::cell::Cell::new(0);
    list(|_| {
        calls.set(calls.get() + 1);
        1
    });
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_zero_handle_forward() {
    // The handle 0 (edge — the element absent in the host model)
    // is a legitimate value — it forwards as-is.
    assert_eq!(list(|_| 0), 0);
}

#[test]
fn unit_security_extreme_handle_no_panic() {
    // Security pin: the extreme handle forwards cleanly.
    assert_eq!(list(|_| u64::MAX), u64::MAX);
}

#[test]
fn unit_repeated_calls_independent() {
    // The port carries no state — repeated calls query each time.
    for expected in [7u64, 0, u64::MAX] {
        assert_eq!(list(move |_| expected), expected);
    }
}

#[test]
fn family_pair_single_vs_multi_query() {
    // Family pin: the sibling getters — the B211 cards port does a
    // MULTI-element querySelectorAll («.zen-library-space» —
    // singular tail, Vec result); this port does the SINGLE-element
    // querySelector («.zen-library-spaces» — PLURAL tail, one
    // handle; witness: the selectors differ by exactly the plural
    // «s», the seams differ by arity).
    let cards = rewritten_rust::zen::library::cards(|s| {
        assert_eq!(s, ".zen-library-space");
        vec![1, 2]
    });
    assert_eq!(cards, vec![1, 2]);
    let one = list(|s| {
        assert_eq!(s, ".zen-library-spaces");
        9
    });
    assert_eq!(one, 9);
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let mut expect = Vec::new();
        ref_list(&mut expect);
        let seen = RefCell::new(Vec::new());
        let result = list(|s| {
            seen.borrow_mut().push(s.to_string());
            i
        });
        assert_eq!(*seen.borrow(), expect, "case {i}");
        assert_eq!(result, i, "case {i}");
    }
}
