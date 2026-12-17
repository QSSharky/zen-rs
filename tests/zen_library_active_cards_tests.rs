// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#activeCards()` —
// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:249`
// (Q1724 — size 4): `const active = gZenWorkspaces
// .activeWorkspace; return this.#cards.filter(card => card.dataset
// .uuid === active);` — the FILTER + STRICT-EQUALITY logic
// port-side. Citation: ZenLibrarySpacesSection.mjs:249 — the queue
// row Q1724 (own line, exact, no range). Pins from probe
// b211_probe.js P3 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::library::active_cards;

/// The IN-TEST reference — an independent filter model.
fn ref_active(cards: &[(u64, String)], active: &str) -> Vec<u64> {
    // JS: cards.filter(card => card.dataset.uuid === active).
    let mut out = Vec::new();
    for &(handle, ref uuid) in cards {
        if uuid == active {
            out.push(handle);
        }
    }
    out
}

fn sample() -> Vec<(u64, String)> {
    vec![
        (1, "a".to_string()),
        (2, "b".to_string()),
        (3, "a".to_string()),
        (4, "c".to_string()),
    ]
}

#[test]
fn unit_filter_keeps_matches() {
    // P3: the uuid === active cards survive (both «a» cards).
    assert_eq!(active_cards(&sample(), "a"), vec![1, 3]);
}

#[test]
fn unit_order_preserved() {
    // The filter preserves the input order (1 before 3).
    let result = active_cards(&sample(), "a");
    assert_eq!(result, vec![1, 3]);
    assert!(result.windows(2).all(|w| w[0] < w[1]));
}

#[test]
fn unit_no_match_empty() {
    // P3: no uuid matches «zz» — the result is EMPTY.
    assert!(active_cards(&sample(), "zz").is_empty());
}

#[test]
fn unit_case_strict() {
    // P3: the STRICT equality — «A» does NOT match «a» (case
    // matters; JS === is case-sensitive).
    let cards = vec![(1, "A".to_string())];
    assert!(active_cards(&cards, "a").is_empty());
    assert_eq!(active_cards(&cards, "A"), vec![1]);
}

#[test]
fn unit_empty_input() {
    // The empty cards list yields the empty result.
    assert!(active_cards(&[], "a").is_empty());
}

#[test]
fn unit_all_match() {
    // Every card matches — all handles survive in order.
    let cards = vec![
        (7, "x".to_string()),
        (8, "x".to_string()),
        (9, "x".to_string()),
    ];
    assert_eq!(active_cards(&cards, "x"), vec![7, 8, 9]);
}

#[test]
fn unit_single_match() {
    // The single match survives.
    let cards = vec![(4, "c".to_string())];
    assert_eq!(active_cards(&cards, "c"), vec![4]);
}

#[test]
fn family_pair_pure_array_logic() {
    // Family pin: the pure array-logic family — the B208
    // badge_download port computes findLast ?? at(-1) over an
    // injected handle list (no DOM); this port computes the
    // strict-equality filter over an injected (handle, uuid) list
    // (witness: both ports are seam-free pure functions over their
    // input lists).
    let badge = rewritten_rust::zen::library::badge_download(&[1, 2, 3], |_| false);
    assert_eq!(badge, Some(3));
    let filtered = active_cards(&sample(), "b");
    assert_eq!(filtered, vec![2]);
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift (the i%4 spread covers
    // four active-workspace shapes).
    for i in 0..1000 {
        let active = match i % 4 {
            0 => "a",
            1 => "b",
            2 => "c",
            _ => "zz",
        };
        let cards = sample();
        let expect = ref_active(&cards, active);
        let actual = active_cards(&cards, active);
        assert_eq!(actual, expect, "case {i}");
    }
}
