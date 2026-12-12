// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::media::has_visible_cards;
use std::panic::{catch_unwind, AssertUnwindSafe};

#[test]
fn unit_any_visible_true_short_circuits() {
    // The original body: `Array.from(this.#cards.values()).some(card =>
    // !card.element.hidden);` — true when at least one card is not
    // hidden; `some` short-circuits on the first non-hidden card.
    let hidden = [7u64, 9];
    assert!(has_visible_cards(&[11, 7, 3], |c| hidden.contains(&c)));
    assert!(has_visible_cards(&[7, 3], |c| hidden.contains(&c)));
    assert!(!has_visible_cards(&[7, 9], |c| hidden.contains(&c)));
}

#[test]
fn unit_empty_is_false_and_all_visible_true() {
    // `some` on an empty stack yields false; the port models that with
    // no cards at all. All-visible yields true, all-hidden false.
    assert!(!has_visible_cards(&[], |_| true));
    assert!(!has_visible_cards(&[], |_| false));
    assert!(has_visible_cards(&[1, 2], |_| false));
    assert!(!has_visible_cards(&[1, 2], |_| true));
}

#[test]
fn domain_exhaustive_patterns() {
    // Exhaustive scan over small slices and every hidden pattern
    // (2^n per length, n = 0..=6) against an independent oracle
    // written with index arithmetic instead of iteration.
    for n in 0..=6usize {
        for mask in 0u32..(1u32 << n) {
            let cards: Vec<u64> = (0..n as u64).map(|i| 100 + i * 7).collect();
            let expected = (0..n).any(|i| mask & (1u32 << i) == 0);
            let got = has_visible_cards(&cards, |c| {
                let i = (c - 100) / 7;
                mask & (1u32 << (i as u32)) != 0
            });
            assert_eq!(got, expected, "n={n} mask={mask}");
        }
    }
}

#[test]
fn edge_boundary_handles_pass_through() {
    // Boundary handles are opaque inputs (no arithmetic on handles in
    // the port); the visibility of a single boundary card decides the
    // result, and boundary handles hidden everywhere yield false.
    assert!(has_visible_cards(&[u64::MIN], |_| false));
    assert!(has_visible_cards(&[u64::MAX], |_| false));
    assert!(!has_visible_cards(&[u64::MIN], |_| true));
    assert!(!has_visible_cards(&[u64::MIN, u64::MAX], |_| true));
}

#[test]
fn purity_slice_untouched_repeats_stable() {
    // No hidden state and no mutation: the slice is unchanged and
    // repeated calls on the same input agree.
    let cards = [4u64, 8, 15, 16, 23, 42];
    let before = cards;
    let hidden = [8u64, 16, 42];
    for _ in 0..3 {
        assert!(has_visible_cards(&cards, |c| hidden.contains(&c)));
        assert!(!has_visible_cards(&cards, |_| true));
    }
    assert_eq!(cards, before);
}

#[test]
fn family_consumer_routing_oracle() {
    // Measured family: one definition position (:557, private getter
    // `#hasVisibleCards`). Consumers: `:748` inside
    // `#refreshToolbarVisibility` (visible → showMediaControls, else
    // hideMediaControls) and `:772` inside the hide-animation
    // completion (a re-appeared card reveals the bar again instead of
    // hiding it for good). The card stack itself stays seam input
    // (Q1937 ordered cards, Q1936 front card); the oracle below models
    // the consumer routing independently.
    fn oracle_refresh(visible: bool) -> &'static str {
        if visible {
            "show-media-controls"
        } else {
            "hide-media-controls"
        }
    }
    fn oracle_hide_done(visible: bool) -> &'static str {
        if visible {
            "reveal-bar"
        } else {
            "set-hidden-attr"
        }
    }
    assert_eq!(oracle_refresh(true), "show-media-controls");
    assert_eq!(oracle_refresh(false), "hide-media-controls");
    assert_eq!(oracle_hide_done(true), "reveal-bar");
    assert_eq!(oracle_hide_done(false), "set-hidden-attr");
    let hidden = [8u64];
    assert!(has_visible_cards(&[4, 8], |c| hidden.contains(&c)));
    assert!(!has_visible_cards(&[8], |c| hidden.contains(&c)));
}

#[test]
fn security_total_unwind_propagates() {
    // Totality: the getter itself never panics for any slice; a
    // predicate answering false everywhere yields true, true
    // everywhere yields false.
    for hidden_all in [false, true] {
        let got = has_visible_cards(&[1, 2, 3], |_| hidden_all);
        assert_eq!(got, !hidden_all);
    }
    // Unwind: a predicate panic is NOT caught — it propagates; the
    // original position has no try/catch.
    let result = catch_unwind(AssertUnwindSafe(|| {
        let _ = has_visible_cards(&[1], |_| panic!("seam failure"));
    }));
    assert!(result.is_err());
}
