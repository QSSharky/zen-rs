// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onLibraryOpening()` —
// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:237`
// (Q1723 — size 7): `this.#fillStrips(false, null, this
// .#activeCards()); this.#watchCards();` — the TWO-leg delegation
// with the VERBATIM false/null literals. Citation:
// ZenLibrarySpacesSection.mjs:237 — the queue row Q1723 (own line,
// exact, no range). Pins from probe b211_probe.js P2 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::on_library_opening;
use std::cell::RefCell;

/// The IN-TEST reference — an independent delegation model.
fn ref_opening(seen: &mut Vec<String>, active: Vec<u64>) {
    // JS: fillStrips(false, null, activeCards); then watchCards.
    seen.push(format!(
        "fill:{},{},{}",
        "false",
        "null",
        active
            .iter()
            .map(u64::to_string)
            .collect::<Vec<_>>()
            .join(",")
    ));
    seen.push("watch".to_string());
}

#[test]
fn unit_fill_args_verbatim() {
    // P2: the rebuild=false + uuids=null literals reach the
    // fillStrips seam (verbatim — NOT true/Some).
    let triple = RefCell::new((false, None, Vec::new()));
    on_library_opening(
        vec![11, 12],
        |rebuild, uuids, cards| *triple.borrow_mut() = (rebuild, uuids, cards),
        || (),
    );
    let (rebuild, uuids, cards) = &*triple.borrow();
    assert!(!rebuild);
    assert_eq!(*uuids, None);
    assert_eq!(*cards, vec![11, 12]);
}

#[test]
fn unit_order_fill_then_watch() {
    // P2 order witness: fillStrips FIRST, watchCards SECOND.
    let order = RefCell::new(Vec::new());
    on_library_opening(
        vec![1],
        |_, _, _| order.borrow_mut().push("fill"),
        || order.borrow_mut().push("watch"),
    );
    assert_eq!(*order.borrow(), vec!["fill", "watch"]);
}

#[test]
fn unit_cards_forward() {
    // The resolved active-cards list flows verbatim into the seam.
    let seen = RefCell::new(Vec::new());
    on_library_opening(
        vec![5, 6, 7],
        |_, _, cards| *seen.borrow_mut() = cards,
        || (),
    );
    assert_eq!(*seen.borrow(), vec![5, 6, 7]);
}

#[test]
fn unit_empty_cards_forward() {
    // An EMPTY active-cards list is legitimate — it forwards as-is
    // (the seam still runs — no guard here).
    let calls = std::cell::Cell::new(0);
    on_library_opening(
        Vec::new(),
        |_, _, _| calls.set(calls.get() + 1),
        || calls.set(calls.get() + 1),
    );
    assert_eq!(calls.get(), 2);
}

#[test]
fn unit_each_leg_once() {
    // One call in — one fill + one watch (no duplication).
    let calls = std::cell::Cell::new(0);
    on_library_opening(
        vec![1],
        |_, _, _| calls.set(calls.get() + 1),
        || calls.set(calls.get() + 1),
    );
    assert_eq!(calls.get(), 2);
}

#[test]
fn unit_security_extreme_handles_no_panic() {
    // Security pin: the extreme card handle flows through.
    let seen = RefCell::new(Vec::new());
    on_library_opening(
        vec![u64::MAX],
        |_, _, cards| *seen.borrow_mut() = cards,
        || (),
    );
    assert_eq!(*seen.borrow(), vec![u64::MAX]);
}

#[test]
fn family_pair_fill_strips_delegation() {
    // Family pin: the fillStrips delegation family — the existing
    // refresh_strips_now port (Q1715) delegates fillStrips(true)
    // with ONE argument; this opening hook delegates fillStrips
    // (false, null, cards) with THREE (witness: the literals
    // DIFFER — true vs false/null — same seam shape, different
    // call-site arity).
    let now_rebuild = std::cell::Cell::new(false);
    rewritten_rust::zen::library::refresh_strips_now(|rebuild| now_rebuild.set(rebuild));
    assert!(now_rebuild.get());
    let opening_rebuild = std::cell::Cell::new(true);
    on_library_opening(vec![1], |rebuild, _, _| opening_rebuild.set(rebuild), || ());
    assert!(!opening_rebuild.get());
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift (the i%3 spread covers
    // three active-list shapes).
    for i in 0..1000 {
        let active: Vec<u64> = match i % 3 {
            0 => vec![i as u64],
            1 => vec![],
            _ => vec![i as u64, i as u64 + 1],
        };
        let mut expect = Vec::new();
        ref_opening(&mut expect, active.clone());
        let seen = RefCell::new(Vec::new());
        on_library_opening(
            active,
            |_, _, cards| {
                seen.borrow_mut().push(format!(
                    "fill:{},{},{}",
                    "false",
                    "null",
                    cards
                        .iter()
                        .map(u64::to_string)
                        .collect::<Vec<_>>()
                        .join(",")
                ));
            },
            || seen.borrow_mut().push("watch".to_string()),
        );
        assert_eq!(*seen.borrow(), expect, "case {i}");
    }
}
