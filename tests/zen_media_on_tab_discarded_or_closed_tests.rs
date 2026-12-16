// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onTabDiscardedOrClosed(event)` —
// `src/zen/media/ZenMediaController.sys.mjs:633` (Q1944): the
// linked-browser guard + the destroy-all-matches sweep. Pins from
// probe b113_probe.js P4 (Node v24 host-language reimplementation
// with recording harness; NOT original-code runs).
use rewritten_rust::zen::media::{card_for_browser, on_tab_discarded_or_closed};
use std::cell::RefCell;

#[derive(Default)]
struct Harness {
    log: RefCell<Vec<String>>,
}

fn cards_with_ids() -> (Vec<u64>, Vec<(u64, u64)>) {
    // (card id, browser id) — mirrors probe P4's fixture.
    (vec![1, 2, 3], vec![(1, 10), (2, 20), (3, 10)])
}

#[test]
fn unit_no_linked_browser_early_return() {
    // P4a: no linkedBrowser → EARLY return — the card collection is
    // NEVER visited (zero id reads, zero destroys).
    let h = Harness::default();
    let (cards, ids) = cards_with_ids();
    let reads = std::cell::Cell::new(0_usize);
    on_tab_discarded_or_closed(
        None,
        &cards,
        |c| {
            reads.set(reads.get() + 1);
            ids.iter()
                .find(|(card, _)| *card == c)
                .map(|(_, id)| *id)
                .unwrap_or(u64::MAX)
        },
        |c| h.log.borrow_mut().push(format!("destroy:{c}")),
    );
    assert!(h.log.borrow().is_empty());
    assert_eq!(reads.get(), 0);
}

#[test]
fn unit_destroys_all_matches_not_first() {
    // P4b: BOTH cards with the target browser id are destroyed —
    // the sweep is ALL matches (the contrast with the find-first
    // card_for_browser family — the pin witness).
    let h = Harness::default();
    let (cards, ids) = cards_with_ids();
    on_tab_discarded_or_closed(
        Some(10),
        &cards,
        |c| {
            ids.iter()
                .find(|(card, _)| *card == c)
                .map(|(_, id)| *id)
                .unwrap_or(u64::MAX)
        },
        |c| h.log.borrow_mut().push(format!("destroy:{c}")),
    );
    assert_eq!(
        *h.log.borrow(),
        vec!["destroy:1".to_string(), "destroy:3".to_string()]
    );
}

#[test]
fn unit_single_match() {
    // P4c: one matching card → one destroy.
    let h = Harness::default();
    let (cards, ids) = cards_with_ids();
    on_tab_discarded_or_closed(
        Some(20),
        &cards,
        |c| {
            ids.iter()
                .find(|(card, _)| *card == c)
                .map(|(_, id)| *id)
                .unwrap_or(u64::MAX)
        },
        |c| h.log.borrow_mut().push(format!("destroy:{c}")),
    );
    assert_eq!(*h.log.borrow(), vec!["destroy:2".to_string()]);
}

#[test]
fn unit_no_match_empty_sweep() {
    // P4d: the linked browser matches NO card → zero destroys (the
    // sweep runs but finds nothing).
    let h = Harness::default();
    let (cards, ids) = cards_with_ids();
    on_tab_discarded_or_closed(
        Some(99),
        &cards,
        |c| {
            ids.iter()
                .find(|(card, _)| *card == c)
                .map(|(_, id)| *id)
                .unwrap_or(u64::MAX)
        },
        |c| h.log.borrow_mut().push(format!("destroy:{c}")),
    );
    assert!(h.log.borrow().is_empty());
}

#[test]
fn unit_insertion_order_sweep() {
    // The sweep visits the snapshot in insertion order (card 1
    // before card 3 — the Array.from(values()) order).
    let h = Harness::default();
    let (cards, ids) = cards_with_ids();
    on_tab_discarded_or_closed(
        Some(10),
        &cards,
        |c| {
            ids.iter()
                .find(|(card, _)| *card == c)
                .map(|(_, id)| *id)
                .unwrap_or(u64::MAX)
        },
        |c| h.log.borrow_mut().push(format!("destroy:{c}")),
    );
    let log = h.log.borrow();
    assert_eq!(log[0], "destroy:1");
    assert_eq!(log[1], "destroy:3");
}

#[test]
fn unit_empty_collection() {
    // The empty collection with a linked browser → zero visits.
    let h = Harness::default();
    on_tab_discarded_or_closed(
        Some(10),
        &[],
        |_| panic!("id read on empty"),
        |c| h.log.borrow_mut().push(format!("destroy:{c}")),
    );
    assert!(h.log.borrow().is_empty());
}

#[test]
fn family_vs_card_for_browser() {
    // The family pin: card_for_browser (Q1940) is FIND-FIRST (the
    // scan stops at the first match); this sweep destroys ALL
    // matches — the same collection, opposite multiplicity.
    let (cards, ids) = cards_with_ids();
    let id_of = |c: u64| {
        ids.iter()
            .find(|(card, _)| *card == c)
            .map(|(_, id)| *id)
            .unwrap_or(u64::MAX)
    };
    // find-first: card 1 only.
    assert_eq!(card_for_browser(&cards, 10, id_of), Some(1));
    // sweep: cards 1 AND 3.
    let h = Harness::default();
    on_tab_discarded_or_closed(Some(10), &cards, id_of, |c| {
        h.log.borrow_mut().push(format!("destroy:{c}"))
    });
    assert_eq!(h.log.borrow().len(), 2);
}

#[test]
fn purity_repeated_calls_identical() {
    // Repeated identical calls — identical logs.
    let h = Harness::default();
    let (cards, ids) = cards_with_ids();
    let run = || {
        on_tab_discarded_or_closed(
            Some(10),
            &cards,
            |c| {
                ids.iter()
                    .find(|(card, _)| *card == c)
                    .map(|(_, id)| *id)
                    .unwrap_or(u64::MAX)
            },
            |c| h.log.borrow_mut().push(format!("destroy:{c}")),
        );
    };
    run();
    run();
    assert_eq!(h.log.borrow().len(), 4);
    assert_eq!(h.log.borrow()[0], h.log.borrow()[2]);
}

#[test]
fn security_no_surface() {
    // The domain is Option<u64> + &[u64] + two seams: hostile ids
    // are inert data; the sweep is total.
    let h = Harness::default();
    let cards = [u64::MAX, 0];
    let ids = [(u64::MAX, u64::MAX), (0, u64::MIN)];
    on_tab_discarded_or_closed(
        Some(u64::MAX),
        &cards,
        |c| {
            ids.iter()
                .find(|(card, _)| *card == c)
                .map(|(_, id)| *id)
                .unwrap_or(u64::MAX)
        },
        |c| h.log.borrow_mut().push(format!("destroy:{c}")),
    );
    assert_eq!(
        *h.log.borrow(),
        vec!["destroy:18446744073709551615".to_string()]
    );
}
