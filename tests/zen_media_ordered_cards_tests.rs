// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `orderedCards()` —
// `src/zen/media/ZenMediaController.sys.mjs:552` (Q1937): the
// newest-first stack order (`Array.from(values()).reverse()`). Pins
// from probe b110_probe.js P2 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::media::{front_card, ordered_cards};

#[test]
fn unit_reversed_newest_first() {
    // P2a: [1,2,3] (insertion/oldest-first) → [3,2,1] (newest first
    // — the comment at :553: "Newest media sits at the front").
    assert_eq!(ordered_cards(&[1, 2, 3]), vec![3, 2, 1]);
}

#[test]
fn edge_empty() {
    // P2c: the empty collection → empty result.
    assert_eq!(ordered_cards(&[]), Vec::<u64>::new());
}

#[test]
fn edge_single_unchanged() {
    // P2d: a one-card stack — reversal is the identity.
    assert_eq!(ordered_cards(&[7]), vec![7]);
}

#[test]
fn unit_input_slice_immovable() {
    // P2b witness: the original mutates only the `Array.from` COPY —
    // the Map stays insertion-ordered. Rust slices are immutably
    // borrowed here: the input cannot be mutated at the type level.
    let input = [1_u64, 2, 3];
    let out = ordered_cards(&input);
    assert_eq!(input, [1, 2, 3]); // untouched
    assert_eq!(out, vec![3, 2, 1]);
}

#[test]
fn family_front_card_consumes_ordered_output() {
    // The family pin: `front_card(front_to_back, …)` consumes the
    // front-to-back order — `ordered_cards` output IS that order
    // (newest first). The front card = the first non-hidden of the
    // REVERSED stack = the newest visible card.
    let stack = [1_u64, 2, 3]; // oldest → newest
    let front_to_back = ordered_cards(&stack);
    assert_eq!(front_to_back, vec![3, 2, 1]);
    // The newest (3) is hidden → the front is 2.
    assert_eq!(front_card(&front_to_back, |c| c == 3), Some(2));
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical results.
    for _ in 0..1000 {
        assert_eq!(ordered_cards(&[1, 2, 3]), vec![3, 2, 1]);
    }
}

#[test]
fn security_no_surface() {
    // The domain is &[u64] → Vec<u64>: no injection surface; the
    // reversal is total; hostile handles are inert data.
    let extreme = [u64::MAX, u64::MIN, 0];
    assert_eq!(ordered_cards(&extreme), vec![0, u64::MIN, u64::MAX]);
}
