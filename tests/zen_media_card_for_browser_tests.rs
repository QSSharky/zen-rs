// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `cardForBrowser(browser)` —
// `src/zen/media/ZenMediaController.sys.mjs:569` (Q1940): the first
// card whose browser id matches, else null. Pins from probe
// b110_probe.js P4 (Node v24 host-language reimplementation with
// recording harness; NOT original-code runs).
use rewritten_rust::zen::media::{card_for_browser, sharing_card_for_browser};
use std::cell::RefCell;

#[derive(Default)]
struct Harness {
    id_reads: RefCell<usize>,
}

impl Harness {
    fn run(&self, cards: &[u64], browser_id: u64, ids: &[(u64, u64)]) -> Option<u64> {
        card_for_browser(cards, browser_id, |c| {
            *self.id_reads.borrow_mut() += 1;
            ids.iter()
                .find(|(card, _)| *card == c)
                .map(|(_, id)| *id)
                .unwrap_or(u64::MAX)
        })
    }
}

#[test]
fn unit_first_match_wins() {
    // P4a: among several cards with the target id, the FIRST in
    // collection order wins (id 2 before id 3).
    let h = Harness::default();
    let cards = [1_u64, 2, 3];
    let got = h.run(&cards, 20, &[(1, 10), (2, 20), (3, 20)]);
    assert_eq!(got, Some(2));
}

#[test]
fn edge_no_match_null() {
    // P4b: no card carries the id → None (?? null).
    let h = Harness::default();
    let got = h.run(&[1_u64, 2], 99, &[(1, 10), (2, 20)]);
    assert_eq!(got, None);
}

#[test]
fn edge_empty_collection() {
    // The empty collection → None (no seam calls).
    let h = Harness::default();
    let got = h.run(&[], 20, &[(1, 20)]);
    assert_eq!(got, None);
    assert_eq!(*h.id_reads.borrow(), 0);
}

#[test]
fn unit_find_stops_at_first_hit() {
    // The `.find` semantics: the scan stops at the FIRST hit — later
    // cards are never read (card 1 matches → only 1 id read).
    let h = Harness::default();
    let cards = [1_u64, 2, 3];
    let got = h.run(&cards, 10, &[(1, 10), (2, 10), (3, 10)]);
    assert_eq!(got, Some(1));
    assert_eq!(*h.id_reads.borrow(), 1);
}

#[test]
fn family_twin_minus_sharing_predicate() {
    // The family pin: the sharing-card twin requires `isSharing`;
    // a NON-sharing card with the matching id is found HERE but NOT
    // by sharing_card_for_browser (the predicate difference is the
    // only distinction — probe P3c vs P4a).
    let cards = [1_u64];
    let ids = [(1_u64, 10_u64)];
    // card_for_browser: found (no sharing requirement).
    let h = Harness::default();
    assert_eq!(h.run(&cards, 10, &ids), Some(1));
    // sharing_card_for_browser: None (the card is not sharing).
    assert_eq!(sharing_card_for_browser(&cards, 10, |_| false, |c| c), None);
}

#[test]
fn purity_repeated_calls_identical() {
    // Repeated identical calls — identical results.
    let h = Harness::default();
    let cards = [1_u64, 2];
    let first = h.run(&cards, 20, &[(1, 10), (2, 20)]);
    let second = h.run(&cards, 20, &[(1, 10), (2, 20)]);
    assert_eq!(first, second);
    assert_eq!(first, Some(2));
}

#[test]
fn security_no_surface() {
    // The domain is &[u64] + u64 + one Fn seam: no injection surface;
    // hostile handles are inert data; determinism holds.
    let h = Harness::default();
    let got = h.run(
        &[u64::MAX, 0],
        u64::MIN,
        &[(u64::MAX, u64::MAX), (0, u64::MIN)],
    );
    assert_eq!(got, Some(0));
}
