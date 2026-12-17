// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `copyForTab(tab)` —
// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:728`
// (Q1746 — size 10): `for (const card of this.#cards) { for (const
// copy of card.querySelectorAll(".zen-library-space-tabs tab")) { if
// (this.#realElements.get(copy) === tab) { return copy; } } } return
// null;` — the NESTED-LOOP first-match search. Citation:
// ZenLibrarySpacesSection.mjs:728 — the queue row Q1746 (own line,
// exact, no range). Pins from probe b213_probe.js P2 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::copy_for_tab;
use std::cell::RefCell;

/// The IN-TEST reference — an independent nested-search model.
fn ref_copy_for_tab(
    cards: &[u64],
    tab: u64,
    copies_of: impl Fn(u64, &str) -> Vec<u64>,
    real_of: impl Fn(u64) -> Option<u64>,
) -> Option<u64> {
    // JS: outer card loop → inner copy loop → first match.
    for card in cards {
        for copy in copies_of(*card, ".zen-library-space-tabs tab") {
            if real_of(copy) == Some(tab) {
                return Some(copy);
            }
        }
    }
    None
}

#[test]
fn unit_selector_verbatim() {
    // P2: the VERBATIM compound selector «.zen-library-space-tabs
    // tab» (space-separated descendant selector) reaches the
    // querySelectorAll seam.
    let selector = RefCell::new(String::new());
    copy_for_tab(
        &[1],
        77,
        |_, sel| {
            *selector.borrow_mut() = sel.to_string();
            Vec::new()
        },
        |_| None,
    );
    assert_eq!(*selector.borrow(), ".zen-library-space-tabs tab");
}

#[test]
fn unit_first_match_wins() {
    // P2: the FIRST match wins — the earlier copy (in the inner
    // order) returns even when later copies also match.
    let result = copy_for_tab(
        &[1],
        77,
        |_, _| vec![10, 11, 12],
        |copy| if copy >= 10 { Some(77) } else { None },
    );
    assert_eq!(result, Some(10));
}

#[test]
fn unit_outer_order() {
    // P2: the OUTER card order — card 1 searched before card 2
    // (the match in card 2 only).
    let result = copy_for_tab(
        &[1, 2],
        55,
        |card, _| if card == 1 { vec![10] } else { vec![20] },
        |copy| if copy == 20 { Some(55) } else { None },
    );
    assert_eq!(result, Some(20));
}

#[test]
fn unit_inner_before_outer_conflict() {
    // The inner-order witness: card 1's LAST copy matches AND
    // card 2's FIRST copy matches — card 1's copy wins (outer
    // order dominates).
    let result = copy_for_tab(
        &[1, 2],
        9,
        |card, _| {
            if card == 1 {
                vec![10, 11]
            } else {
                vec![20, 21]
            }
        },
        |copy| match copy {
            11 => Some(9),
            20 => Some(9),
            _ => None,
        },
    );
    assert_eq!(result, Some(11));
}

#[test]
fn unit_no_match_none() {
    // P2: no realElements match → None.
    let result = copy_for_tab(&[1, 2], 99, |_, _| vec![10, 20], |_| Some(1));
    assert_eq!(result, None);
}

#[test]
fn unit_empty_cards_none() {
    // P2: the empty cards list → None (the query never runs).
    let queries = std::cell::Cell::new(0);
    let result = copy_for_tab(
        &[],
        77,
        |_, _| {
            queries.set(queries.get() + 1);
            vec![10]
        },
        |_| Some(77),
    );
    assert_eq!(result, None);
    assert_eq!(queries.get(), 0);
}

#[test]
fn unit_empty_inner_none() {
    // The empty inner query result → the outer loop continues.
    let result = copy_for_tab(
        &[1, 2],
        77,
        |card, _| {
            if card == 1 {
                Vec::new()
            } else {
                vec![20]
            }
        },
        |copy| if copy == 20 { Some(77) } else { None },
    );
    assert_eq!(result, Some(20));
}

#[test]
fn unit_security_extreme_handles_no_panic() {
    // Security pin: the extreme handles flow through the loops.
    let result = copy_for_tab(
        &[u64::MAX],
        u64::MAX,
        |_, _| vec![u64::MAX],
        |copy| {
            if copy == u64::MAX {
                Some(u64::MAX)
            } else {
                None
            }
        },
    );
    assert_eq!(result, Some(u64::MAX));
}

#[test]
fn family_pair_scan_direction() {
    // Family pin: the scan-direction contrast — the B208
    // badge_download port scans from the END (findLast — the
    // reverse-scan witness); this port scans from the BEGINNING
    // (first-match — the outer-first witness); same injected-list
    // shape, OPPOSITE directions.
    let badge = rewritten_rust::zen::library::badge_download(&[1, 2, 3], |_| true);
    assert_eq!(badge, Some(3), "badge takes the LAST");
    let first = copy_for_tab(
        &[1],
        7,
        |_, _| vec![5, 6],
        |copy| {
            if copy == 5 || copy == 6 {
                Some(7)
            } else {
                None
            }
        },
    );
    assert_eq!(first, Some(5), "copy_for_tab takes the FIRST");
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift (the i%4 spread covers
    // match-in-card-1/card-2/none/empty-inner shapes).
    for i in 0..1000 {
        let cards = [i as u64, i as u64 + 1];
        let copies_of = |card: u64, _sel: &str| -> Vec<u64> {
            match i % 4 {
                0 | 1 => vec![card * 10, card * 10 + 1],
                2 => vec![card * 10],
                _ => Vec::new(),
            }
        };
        let real_of = |copy: u64| -> Option<u64> {
            if i % 4 == 3 {
                None
            } else if copy == (i as u64 + 1) * 10 + 1 {
                Some(i as u64 + 1)
            } else {
                Some(copy % 3)
            }
        };
        let tab = if i % 4 == 3 { i as u64 + 1 } else { i as u64 };
        let expect = ref_copy_for_tab(&cards, tab, &copies_of, &real_of);
        let actual = copy_for_tab(&cards, tab, &copies_of, &real_of);
        assert_eq!(actual, expect, "case {i}");
    }
}
