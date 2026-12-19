// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B364 (2026-12-20): backs queue Q2221 isHiddenWithin —
// original src/zen/settings/sections/ZenSettingsFilter.mjs:165.
// Ground truth: probe b364_probe.js 21/21 (pins H1-H9). The
// step sibling (Q1429) is name-only (the B348 self-citation
// discipline).
#![forbid(unsafe_code)]

use rewritten_rust::zen::settings::is_hidden_within;

#[test]
fn unit_element_hidden() {
    // H1 — the hidden element itself (first pair, no ancestor):
    // true (:167).
    assert!(is_hidden_within(&[(true, false)]));
}

#[test]
fn unit_clean_walk() {
    // H2 — the ancestor reached, nothing hidden: false (:166).
    assert!(!is_hidden_within(&[(false, false), (false, true)]));
}

#[test]
fn behavioral_ancestor_hidden_ignored() {
    // H3 — the ancestor IS hidden: false (the guard stops the
    // walk BEFORE the body — the ancestor hidden is NEVER
    // read; :166).
    assert!(!is_hidden_within(&[(false, false), (true, true)]));
}

#[test]
fn edge_self_ancestor() {
    // H4 — element == ancestor (the first pair carries the
    // flag): false (the guard fires before any hidden check).
    assert!(!is_hidden_within(&[(true, true)]));
}

#[test]
fn edge_empty_chain() {
    // H5 — the empty chain (null element / null-reached
    // walk): false (:170).
    assert!(!is_hidden_within(&[]));
}

#[test]
fn behavioral_deep_hidden() {
    // H6 — the hidden node deep in the chain: true (:167).
    assert!(is_hidden_within(&[
        (false, false),
        (false, false),
        (true, false)
    ]));
}

#[test]
fn behavioral_unreachable_hidden() {
    // H7 — the hidden node AFTER the ancestor is UNREACHABLE
    // (the walk stops at the ancestor — false).
    assert!(!is_hidden_within(&[(false, true), (true, false)]));
}

#[test]
fn purity_deterministic() {
    // H8 — purity: identical chains, identical answers (x2).
    let chain = [(false, false), (true, false)];
    assert!(is_hidden_within(&chain));
    assert_eq!(is_hidden_within(&chain), is_hidden_within(&chain));
}

#[test]
fn unit_clean_no_ancestor() {
    // H9 — all clean, no ancestor pair: false (the walk ends
    // at the chain end — :170).
    assert!(!is_hidden_within(&[(false, false), (false, false)]));
}
