// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::media::front_card;
use std::panic::{catch_unwind, AssertUnwindSafe};

#[test]
fn unit_first_visible_returned() {
    // The original body: `this.#orderedCards.find(card =>
    // !card.element.hidden) ?? null;` — the first non-hidden handle
    // in stack order, or null.
    let hidden = [7u64, 9];
    assert_eq!(front_card(&[11, 7, 3], |c| hidden.contains(&c)), Some(11));
    assert_eq!(front_card(&[7, 3], |c| hidden.contains(&c)), Some(3));
    assert_eq!(front_card(&[7, 9], |c| hidden.contains(&c)), None);
}

#[test]
fn unit_empty_and_all_hidden_are_none() {
    // `find` on an empty stack yields undefined; `?? null` makes it
    // null — the port models null as None. All-hidden behaves the
    // same way.
    assert_eq!(front_card(&[], |_| true), None);
    assert_eq!(front_card(&[], |_| false), None);
    assert_eq!(front_card(&[1, 2], |_| true), None);
}

#[test]
fn domain_exhaustive_patterns() {
    // Exhaustive scan over small slices and every hidden pattern
    // (2^n per length, n = 0..=6) against an independent oracle
    // written with index arithmetic instead of iteration.
    for n in 0..=6usize {
        for mask in 0u32..(1u32 << n) {
            let cards: Vec<u64> = (0..n as u64).map(|i| 100 + i * 7).collect();
            let expected = (0..n).find(|&i| mask & (1u32 << i) == 0).map(|i| cards[i]);
            let got = front_card(&cards, |c| {
                let i = (c - 100) / 7;
                mask & (1u32 << (i as u32)) != 0
            });
            assert_eq!(got, expected, "n={n} mask={mask}");
        }
    }
}

#[test]
fn edge_boundary_handles_and_first_hit() {
    // Boundary handles pass through unchanged (no arithmetic on
    // handles in the port); a first-position hit returns immediately.
    assert_eq!(front_card(&[u64::MIN], |_| false), Some(u64::MIN));
    assert_eq!(front_card(&[u64::MAX], |_| false), Some(u64::MAX));
    assert_eq!(front_card(&[u64::MAX, 5], |_| false), Some(u64::MAX));
    // Hidden boundary handles are skipped, not rewritten.
    assert_eq!(front_card(&[u64::MIN, u64::MAX], |_| true), None);
}

#[test]
fn purity_slice_untouched_repeats_stable() {
    // No hidden state and no mutation: the slice is unchanged and
    // repeated calls on the same input agree.
    let cards = [4u64, 8, 15, 16, 23, 42];
    let before = cards;
    let hidden = [8u64, 16, 42];
    for _ in 0..3 {
        assert_eq!(front_card(&cards, |c| hidden.contains(&c)), Some(4));
    }
    assert_eq!(cards, before);
}

#[test]
fn family_single_position_getter() {
    // Measured family: one definition position (:548). Consumer:
    // `:792` inside `showMediaControls` (null re-hides the bar,
    // otherwise the height is read); test-side reads
    // `zen/tests/media/head.js:67`,
    // `zen/tests/media/browser_media_sharing_two_tabs.js:97`. The
    // private ordered-cards getter (Q1937, `:552`) owns the stack
    // order and stays a seam input; the oracle below models the
    // consumer routing independently.
    fn oracle_route(front: Option<u64>) -> &'static str {
        match front {
            Some(_) => "measure-height",
            None => "rehide-bar",
        }
    }
    assert_eq!(oracle_route(Some(1)), "measure-height");
    assert_eq!(oracle_route(None), "rehide-bar");
    let hidden = [8u64];
    assert_eq!(front_card(&[4, 8], |c| hidden.contains(&c)), Some(4));
    assert_eq!(front_card(&[8], |c| hidden.contains(&c)), None);
}

#[test]
fn security_total_unwind_propagates() {
    // Totality: the getter itself never panics for any slice; a
    // predicate answering false everywhere yields the first card.
    for hidden_all in [false, true] {
        let got = front_card(&[1, 2, 3], |_| hidden_all);
        assert_eq!(got.is_some(), !hidden_all);
    }
    // Unwind: a predicate panic is NOT caught — it propagates; the
    // original position has no try/catch.
    let result = catch_unwind(AssertUnwindSafe(|| {
        let _ = front_card(&[1], |_| panic!("seam failure"));
    }));
    assert!(result.is_err());
}
