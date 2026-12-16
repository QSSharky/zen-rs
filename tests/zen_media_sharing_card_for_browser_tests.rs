// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `sharingCardForBrowser(browser)` —
// `src/zen/media/ZenMediaController.sys.mjs:561` (Q1939): the first
// sharing card whose browser id matches, else null. Pins from probe
// b110_probe.js P3 (Node v24 host-language reimplementation with
// recording harness; NOT original-code runs).
use rewritten_rust::zen::media::sharing_card_for_browser;
use std::cell::RefCell;

#[derive(Default)]
struct Harness {
    sharing_reads: RefCell<usize>,
    id_reads: RefCell<usize>,
}

impl Harness {
    fn run(
        &self,
        cards: &[u64],
        browser_id: u64,
        sharing: &[u64],
        ids: &[(u64, u64)],
    ) -> Option<u64> {
        sharing_card_for_browser(
            cards,
            browser_id,
            |c| {
                *self.sharing_reads.borrow_mut() += 1;
                sharing.contains(&c)
            },
            |c| {
                *self.id_reads.borrow_mut() += 1;
                ids.iter()
                    .find(|(card, _)| *card == c)
                    .map(|(_, id)| *id)
                    .unwrap_or(u64::MAX)
            },
        )
    }
}

#[test]
fn unit_first_match_wins() {
    // P3a: among several sharing cards with the target id, the FIRST
    // in collection order wins (id 2 before id 3).
    let h = Harness::default();
    let cards = [1_u64, 2, 3];
    let got = h.run(&cards, 20, &[2, 3], &[(1, 10), (2, 20), (3, 20)]);
    assert_eq!(got, Some(2));
}

#[test]
fn edge_no_id_match_null() {
    // P3b: no sharing card carries the id → None (?? null).
    let h = Harness::default();
    let cards = [1_u64, 2];
    let got = h.run(&cards, 99, &[1, 2], &[(1, 10), (2, 20)]);
    assert_eq!(got, None);
}

#[test]
fn edge_no_sharing_null() {
    // P3c: the id matches but no card is sharing → None.
    let h = Harness::default();
    let got = h.run(&[1_u64], 10, &[], &[(1, 10)]);
    assert_eq!(got, None);
}

#[test]
fn unit_and_shortcircuit_skips_id_read() {
    // The `&&` SHORT-CIRCUIT: a non-sharing card never reaches the
    // browser-id read (the JS `&&` mirrors — the read-count witness:
    // card 1 is not sharing → its id is NEVER read; the scan stops
    // at the first sharing match).
    let h = Harness::default();
    let cards = [1_u64, 2];
    let got = h.run(&cards, 20, &[2], &[(1, 10), (2, 20)]);
    assert_eq!(got, Some(2));
    assert_eq!(*h.id_reads.borrow(), 1); // only card 2's id read
    assert_eq!(*h.sharing_reads.borrow(), 2); // both sharing-read
}

#[test]
fn edge_empty_collection() {
    // The empty collection → None (no seam calls at all).
    let h = Harness::default();
    let got = h.run(&[], 20, &[1], &[(1, 20)]);
    assert_eq!(got, None);
    assert_eq!(*h.sharing_reads.borrow(), 0);
    assert_eq!(*h.id_reads.borrow(), 0);
}

#[test]
fn unit_nonmatching_id_stops_scan() {
    // The `.find` semantics: the scan stops at the FIRST predicate
    // hit — later cards are never read (the count witness: card 1
    // matches → cards 2/3 unread).
    let h = Harness::default();
    let cards = [1_u64, 2, 3];
    let got = h.run(&cards, 10, &[1, 2, 3], &[(1, 10), (2, 10), (3, 10)]);
    assert_eq!(got, Some(1));
    assert_eq!(*h.id_reads.borrow(), 1);
}

#[test]
fn purity_repeated_calls_identical() {
    // Repeated identical calls — identical results.
    let h = Harness::default();
    let cards = [1_u64, 2];
    let first = h.run(&cards, 20, &[2], &[(1, 10), (2, 20)]);
    let second = h.run(&cards, 20, &[2], &[(1, 10), (2, 20)]);
    assert_eq!(first, second);
    assert_eq!(first, Some(2));
}

#[test]
fn security_no_surface() {
    // The domain is &[u64] + u64 + two Fn seams: no injection surface;
    // hostile handles are inert data; determinism holds.
    let h = Harness::default();
    let got = h.run(&[u64::MAX], u64::MAX, &[u64::MAX], &[(u64::MAX, u64::MAX)]);
    assert_eq!(got, Some(u64::MAX));
}
