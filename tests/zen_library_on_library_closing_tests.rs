// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onLibraryClosing()` —
// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:226`
// (Q1722 — size 10): `this.#cardObserver?.disconnect();
// this.#cardsInView.clear(); for (const card of this.#cards) {
// card.querySelector(".zen-library-space-tabs").replaceChildren(); }
// this.#pendingSpaces = new Set(); clearTimeout(this.#refreshTimer);
// this.#refreshTimer = null;` — the SEVEN-leg order + the optional
// observer chain. Citation: ZenLibrarySpacesSection.mjs:226 — the
// queue row Q1722 (own line, exact, no range). Pins from probe
// b213_probe.js P3 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::library::on_library_closing;
use std::cell::RefCell;

/// The IN-TEST reference — an independent order model.
fn ref_closing(observer: Option<u64>, cards: &[u64]) -> Vec<String> {
    // JS: observer?.disconnect() (skip on None) → cardsInView.clear
    // → per-card query→replace pair → pendingSpaces reset → timer
    // clear. The query leg maps card → 100+card SATURATING (the
    // harness's tab-handle shape; the extreme-handle pin); replace
    // echoes that handle.
    let mut order = Vec::new();
    if let Some(o) = observer {
        order.push(format!("disconnect:{o}"));
    }
    order.push("clearInView".to_string());
    for card in cards {
        order.push(format!("query:{card}:.zen-library-space-tabs"));
        order.push(format!("replace:{}", 100_u64.saturating_add(*card)));
    }
    order.push("resetPending".to_string());
    order.push("clearTimer".to_string());
    order
}

fn closing(order: &RefCell<Vec<String>>, observer: Option<u64>, cards: &[u64]) {
    on_library_closing(
        observer,
        cards,
        |o| order.borrow_mut().push(format!("disconnect:{o}")),
        || order.borrow_mut().push("clearInView".to_string()),
        |card, sel| {
            order.borrow_mut().push(format!("query:{card}:{sel}"));
            100_u64.saturating_add(card)
        },
        |tabs| order.borrow_mut().push(format!("replace:{tabs}")),
        || order.borrow_mut().push("resetPending".to_string()),
        || order.borrow_mut().push("clearTimer".to_string()),
    );
}

#[test]
fn unit_full_order_seven_legs() {
    // P3: the complete order witness — disconnect → clearInView →
    // per-card (query, replace) pairs → resetPending → clearTimer.
    let order = RefCell::new(Vec::new());
    closing(&order, Some(9), &[1, 2]);
    assert_eq!(
        *order.borrow(),
        vec![
            "disconnect:9",
            "clearInView",
            "query:1:.zen-library-space-tabs",
            "replace:101",
            "query:2:.zen-library-space-tabs",
            "replace:102",
            "resetPending",
            "clearTimer",
        ]
    );
}

#[test]
fn unit_null_observer_skips_disconnect() {
    // P3: the observer OPTIONAL CHAIN — None → the disconnect leg
    // NEVER runs (the rest of the order is intact).
    let order = RefCell::new(Vec::new());
    closing(&order, None, &[1]);
    assert!(!order.borrow().iter().any(|s| s.starts_with("disconnect")));
    assert_eq!(
        *order.borrow(),
        ref_closing(None, &[1]),
        "the null-observer order matches the reference"
    );
}

#[test]
fn unit_selector_verbatim() {
    // P3: the VERBATIM selector «.zen-library-space-tabs» reaches
    // the querySelector seam (class selector — NO compound tail,
    // DISTINCT from copy_for_tab's descendant selector).
    let selector = RefCell::new(String::new());
    on_library_closing(
        None,
        &[1],
        |_| (),
        || (),
        |_, sel| {
            *selector.borrow_mut() = sel.to_string();
            0
        },
        |_| (),
        || (),
        || (),
    );
    assert_eq!(*selector.borrow(), ".zen-library-space-tabs");
}

#[test]
fn unit_query_replace_pair_flows() {
    // The per-card pair: the query's tab handle flows INTO the
    // replaceChildren leg (100+card shape).
    let order = RefCell::new(Vec::new());
    closing(&order, Some(1), &[7]);
    assert_eq!(order.borrow()[2], "query:7:.zen-library-space-tabs");
    assert_eq!(order.borrow()[3], "replace:107");
}

#[test]
fn unit_empty_cards_no_query() {
    // The empty cards list → NO query/replace legs at all; the
    // other five legs still run in order.
    let order = RefCell::new(Vec::new());
    closing(&order, Some(3), &[]);
    assert_eq!(
        *order.borrow(),
        vec!["disconnect:3", "clearInView", "resetPending", "clearTimer"]
    );
}

#[test]
fn unit_security_extreme_handles_no_panic() {
    // Security pin: the extreme handles (observer + card) flow
    // through the legs without panic.
    let order = RefCell::new(Vec::new());
    closing(&order, Some(u64::MAX), &[u64::MAX]);
    assert_eq!(*order.borrow(), ref_closing(Some(u64::MAX), &[u64::MAX]));
    assert_eq!(order.borrow()[0], format!("disconnect:{}", u64::MAX));
}

#[test]
fn family_pair_optional_chain_shapes() {
    // Family pin: the OPTIONAL-CHAIN shapes — the B212 space_of
    // ??-fallback RUNS the next leg when the first is None (value
    // selection); this port's ?. guard SKIPS the leg entirely when
    // the observer is None (side-effect skip); witness: both ports
    // consume Option, OPPOSITE reactions.
    let fallback =
        rewritten_rust::zen::library::space_of(1, |_, _| None, |_, _| Some("x".to_string()));
    assert_eq!(fallback, Some("x".to_string()), "?? runs the next leg");
    let disconnects = std::cell::Cell::new(0);
    on_library_closing(
        None,
        &[],
        |_| disconnects.set(disconnects.get() + 1),
        || (),
        |_, _| 0,
        |_| (),
        || (),
        || (),
    );
    assert_eq!(disconnects.get(), 0, "?. skips the leg");
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift (the i%2/i%3 spread
    // covers Some/None observer × non-empty/empty cards).
    for i in 0..1000 {
        let observer = if i % 2 == 0 { Some(i as u64) } else { None };
        let cards = if i % 3 == 0 {
            Vec::new()
        } else {
            vec![i as u64 + 1]
        };
        let expect = ref_closing(observer, &cards);
        let order = RefCell::new(Vec::new());
        closing(&order, observer, &cards);
        assert_eq!(*order.borrow(), expect, "case {i}");
    }
}
