// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::Cell;

use rewritten_rust::zen::common::filter;

/// Independent reference: manual index loop over the input — a
/// different construction from the unit's `for item in items`
/// iteration (no shared code path).
fn reference_filter(items: &[u32], accept: impl Fn(&u32) -> bool) -> Vec<u32> {
    let mut out = Vec::new();
    for index in 0..items.len() {
        if accept(&items[index]) {
            out.push(items[index]);
        }
    }
    out
}

#[test]
fn unit_order_preserving_subsequence() {
    // The original `.filter(callback)` builds a new array keeping the
    // input order of accepted elements (observed at ZenEmojiPicker.
    // mjs:155-157: filteredEmojis preserves this.#emojis order).
    let input = [5u32, 1, 4, 2, 3];
    let is_even = |value: &u32| value % 2 == 0;
    let result = filter(&input, is_even);
    assert_eq!(result, vec![&4, &2]);
    // Order pin: 4 (index 2) precedes 2 (index 3) — input order kept.
}

#[test]
fn unit_predicate_called_once_per_element() {
    // The callback runs exactly once per element (the observed
    // callback body at :156 is a single `.some(...)` test).
    let input = [1u32, 2, 3, 4];
    let calls = Cell::new(0usize);
    let counting = |_item: &u32| {
        calls.set(calls.get() + 1);
        true
    };
    let result = filter(&input, counting);
    assert_eq!(calls.get(), 4);
    assert_eq!(result.len(), 4);
}

#[test]
fn domain_small_exhaustive_oracle() {
    // Exhaustive over every accept-mask of a 4-element input (16
    // predicate shapes) against the independent index-loop reference.
    let input = [10u32, 20, 30, 40];
    for mask in 0u8..16 {
        // Bits 0..3 — one per input value; every mask (16 shapes)
        // selects a distinct subsequence.
        let accept = |value: &u32| match *value {
            10 => mask & 1 == 1,
            20 => (mask >> 1) & 1 == 1,
            30 => (mask >> 2) & 1 == 1,
            40 => (mask >> 3) & 1 == 1,
            _ => false,
        };
        let expected = reference_filter(&input, accept);
        let actual = filter(&input, accept);
        let actual_owned: Vec<u32> = actual.iter().map(|value| **value).collect();
        assert_eq!(actual_owned, expected, "mask {mask}");
    }
}

#[test]
fn edge_empty_input_yields_empty() {
    // Empty domain: the selection is empty regardless of the predicate.
    let input: [u32; 0] = [];
    let result = filter(&input, |_item: &u32| true);
    assert!(result.is_empty());
}

#[test]
fn edge_all_match_and_none_match() {
    // Both extremes of the observed domain (search value matching
    // every tag set vs none): the selection is the full input (same
    // order) resp. empty.
    let input = [1u32, 2, 3];
    let all = filter(&input, |_item: &u32| true);
    assert_eq!(all, vec![&1, &2, &3]);
    let none = filter(&input, |_item: &u32| false);
    assert!(none.is_empty());
}

#[test]
fn purity_input_slice_unchanged() {
    // `.filter` builds a NEW array — the input is not mutated or
    // reordered by the port.
    let mut input = vec![3u32, 1, 2];
    let before = input.clone();
    let result = filter(&input, |item: &u32| *item > 1);
    assert_eq!(input, before);
    assert_eq!(result, vec![&3, &2]);
}

#[test]
fn family_observed_callback_shape_and_reference_identity() {
    // Family pin: the seam composes with the observed callback shape
    // (element tags tested against a captured search value) and the
    // result references the ORIGINAL elements (JS filter keeps the
    // same object references — no copying).
    #[derive(Debug)]
    struct Emoji {
        id: u32,
        tags: Vec<String>,
    }
    let input = [
        Emoji {
            id: 1,
            tags: vec!["cat".to_string()],
        },
        Emoji {
            id: 2,
            tags: vec!["dog".to_string(), "bird".to_string()],
        },
        Emoji {
            id: 3,
            tags: vec!["fish".to_string()],
        },
    ];
    let value = "do";
    let matches_query = |emoji: &Emoji| {
        emoji
            .tags
            .iter()
            .any(|tag| tag.to_lowercase().contains(value))
    };
    let result = filter(&input, matches_query);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].id, 2);
    // Reference identity: the selected element IS the input element.
    assert!(std::ptr::eq(result[0], &input[1]));
}
