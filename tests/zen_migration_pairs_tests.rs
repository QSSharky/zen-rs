// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `pairs(list)` —
// `src/zen/migration/ZenMigrationUtils.sys.mjs:73` (Q1958 — size 10):
// the generic flat-list-to-pairs helper (stride 2; the odd tail is
// dropped). Pins from probe b345_probe.js PA1–PA7 (Node host-language
// reimplementation; NOT original-code runs). The JS `!Array.isArray`
// guard is subsumed by the slice type — the host passes the empty
// slice for the absent list (B236 truthiness family), covered by the
// edge tests below. Family: B345 ZenMigrationUtils helpers (the
// sibling legs are `filter_arc_plan` Q1973 / `of_profile` Q1974 —
// their own binaries).
use rewritten_rust::zen::migration::lib::pairs;

/// The shared run-helper — the signature mirrors the port argument-
/// for-argument (the B270 class: the helper's argument order is
/// structurally guaranteed).
fn run_pairs<T: Clone>(list: &[T]) -> Vec<(T, T)> {
    pairs(list)
}

// PA1: an even length — clean consecutive pairs.
#[test]
fn unit_main_behavior() {
    let out = run_pairs(&["a", "b", "c", "d"]);
    assert_eq!(out, vec![("a", "b"), ("c", "d")]);
}

// PA2: an odd length — the trailing element is DROPPED (the stride-2
// loop guard `i + 1 < list.length`).
#[test]
fn unit_odd_tail_dropped() {
    let out = run_pairs(&["a", "b", "c"]);
    assert_eq!(out, vec![("a", "b")]);
}

// PA6: two elements — exactly one pair.
#[test]
fn behavioral_domain_reference() {
    let out = run_pairs(&["k", "v"]);
    assert_eq!(out, vec![("k", "v")]);
}

// PA3/PA4: empty and single — no pair at all (the single fails
// `i + 1 < 1`).
#[test]
fn edge_guard_boundaries() {
    assert_eq!(run_pairs::<&str>(&[]), vec![]);
    assert_eq!(run_pairs(&["a"]), vec![]);
}

// PA5 (host-extract side): the falsy/absent list arrives as the EMPTY
// slice — the result is [] either way (the JS non-array guard has no
// observable difference from the empty-slice case).
#[test]
fn edge_falsy_empty() {
    assert_eq!(run_pairs::<&str>(&[]), vec![]);
}

// PA6-family contrast: the element type is the generic `T: Clone` —
// the same body pairs heterogeneous slots (numbers here).
#[test]
fn family_contrast_generic_element() {
    let out = run_pairs(&[1u32, 2, 3, 4, 5]);
    assert_eq!(out, vec![(1, 2), (3, 4)]);
}

// PA7: purity — 1000 deterministic calls (the result depends only on
// the input; no hidden state).
#[test]
fn purity_1000_calls() {
    for i in 0..1000 {
        let list: Vec<&str> = (0..(i % 7))
            .map(|j| if j % 2 == 0 { "e" } else { "o" })
            .collect();
        let first = run_pairs(&list);
        let second = run_pairs(&list);
        assert_eq!(first, second);
    }
}
