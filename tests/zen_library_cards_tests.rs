// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get #cards()` —
// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:346`
// (Q1732 — size 3): `return [...this.querySelectorAll
// (".zen-library-space")];` — the VERBATIM class-selector literal
// in the port. Citation: ZenLibrarySpacesSection.mjs:346 — the
// queue row Q1732 (own line, exact, no range). Pins from probe
// b211_probe.js P4 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::library::cards;
use std::cell::RefCell;

/// The IN-TEST reference — an independent literal model.
fn ref_cards(seen: &mut Vec<String>) -> Vec<u64> {
    // JS: querySelectorAll(".zen-library-space") — forward.
    seen.push(".zen-library-space".to_string());
    Vec::new()
}

#[test]
fn unit_selector_verbatim() {
    // P4: the VERBATIM selector «.zen-library-space» reaches the
    // querySelectorAll seam (class selector, dot prefix).
    let selector = RefCell::new(String::new());
    cards(|s| {
        *selector.borrow_mut() = s.to_string();
        Vec::new()
    });
    assert_eq!(*selector.borrow(), ".zen-library-space");
}

#[test]
fn unit_forward() {
    // The query result forwards unchanged.
    let result = cards(|_| vec![5, 6, 7]);
    assert_eq!(result, vec![5, 6, 7]);
}

#[test]
fn unit_empty_forward() {
    // An EMPTY result list is legitimate — it forwards as-is.
    let result = cards(|_| Vec::new());
    assert!(result.is_empty());
}

#[test]
fn unit_seam_called_exactly_once() {
    // One call in — one querySelectorAll (no caching).
    let calls = std::cell::Cell::new(0);
    cards(|_| {
        calls.set(calls.get() + 1);
        Vec::new()
    });
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_security_extreme_handles_no_panic() {
    // Security pin: the extreme card handle forwards cleanly.
    let result = cards(|_| vec![u64::MAX]);
    assert_eq!(result, vec![u64::MAX]);
}

#[test]
fn unit_repeated_calls_independent() {
    // The port carries no state — repeated calls query each time.
    for expected in [vec![1u64], vec![2, 3], Vec::new()] {
        let probe = expected.clone();
        let result = cards(move |_| probe);
        assert_eq!(result, expected);
    }
}

#[test]
fn family_pair_literal_selector_shape() {
    // Family pin: the literal-in-port selector family — the B209
    // on_update_code_button_visual port carries the VERBATIM
    // element id «zen-boost-code»; this port carries the VERBATIM
    // class selector «.zen-library-space» (witness: both literals
    // reach their seams unchanged; the selector has the dot prefix
    // the id lacks).
    let id = RefCell::new(String::new());
    rewritten_rust::zen::boosts::on_update_code_button_visual(
        |name| {
            *id.borrow_mut() = name.to_string();
            1
        },
        Some("x"),
        |_, _, _| (),
    );
    let selector = RefCell::new(String::new());
    cards(|s| {
        *selector.borrow_mut() = s.to_string();
        Vec::new()
    });
    assert_eq!(*id.borrow(), "zen-boost-code");
    assert_eq!(*selector.borrow(), ".zen-library-space");
    assert_ne!(*id.borrow(), *selector.borrow());
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let mut expect = Vec::new();
        ref_cards(&mut expect);
        let seen = RefCell::new(Vec::new());
        let result = cards(|s| {
            seen.borrow_mut().push(s.to_string());
            if i % 2 == 0 {
                vec![i as u64]
            } else {
                Vec::new()
            }
        });
        assert_eq!(*seen.borrow(), expect, "case {i}");
        assert_eq!(result.len(), if i % 2 == 0 { 1 } else { 0 }, "case {i}");
    }
}
