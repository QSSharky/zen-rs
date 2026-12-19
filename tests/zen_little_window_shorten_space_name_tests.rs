// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B356 (2026-12-19): backs queue Q1817 shortenSpaceName —
// original src/zen/little-window/ZenLittleWindowChrome.mjs:732.
// Ground truth: probe b356_probe.js 25/25 (pins S1-S11, W3).
// The failure-text sibling (Q1789) is name-only (the B348
// lesson).
#![forbid(unsafe_code)]

use rewritten_rust::zen::little_window::shorten_space_name;

const ELLIPSIS: char = '\u{2026}';

fn units(n: usize) -> Vec<String> {
    (0..n).map(|i| i.to_string()).collect()
}

#[test]
fn unit_pass_16() {
    // S1 — the boundary: units.length 16 → the ORIGINAL
    // (passthrough; the <= leg is INCLUSIVE at 16).
    assert_eq!(shorten_space_name("orig", &units(16)), "orig");
}

#[test]
fn unit_pass_15() {
    // S2 — units.length 15 → the ORIGINAL.
    assert_eq!(shorten_space_name("orig", &units(15)), "orig");
}

#[test]
fn edge_pass_zero() {
    // S3 — units.length 0 → the ORIGINAL (the empty list is
    // <= 16).
    assert_eq!(shorten_space_name("orig", &[]), "orig");
}

#[test]
fn unit_truncate_17() {
    // S4 — units.length 17 → head 8 ("0".."7") + ELLIPSIS +
    // tail from len-7=10 ("10".."16").
    assert_eq!(
        shorten_space_name("orig", &units(17)),
        format!("01234567{ELLIPSIS}10111213141516")
    );
}

#[test]
fn unit_ellipsis_code_point() {
    // S5 — the ellipsis character: U+2026 EXACT at index 8
    // (the head is 8 single-char units).
    let out = shorten_space_name("o", &units(17));
    assert_eq!(out.chars().nth(8), Some(ELLIPSIS));
}

#[test]
fn behavioral_original_not_join() {
    // S6 — the passthrough returns the ORIGINAL, NOT the join:
    // original "abc" + 5 units — the join would be "abcde"
    // (the output proves the original string).
    let units5: Vec<String> = ["a", "b", "c", "d", "e"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(shorten_space_name("abc", &units5), "abc");
}

#[test]
fn behavioral_kept_arithmetic() {
    // S7 — the kept arithmetic: kept = 16 - 1 = 15; head =
    // ceil(15/2) = 8; tail = 15 - 8 = 7 units from len-7.
    // The 17-unit split: 8 head chars + 7 tail units joined
    // ("10".."16" = 14 chars).
    let out = shorten_space_name("o", &units(17));
    let parts: Vec<&str> = out.split(ELLIPSIS).collect();
    assert_eq!(parts.len(), 2);
    assert_eq!(parts[0].len(), 8);
    assert_eq!(parts[1], "10111213141516");
}

#[test]
fn edge_boundary_disjoint() {
    // S11 — the 16/17 boundary DISJOINTNESS: 16 passes through
    // (no ellipsis), 17 truncates (ellipsis present).
    assert!(!shorten_space_name("O", &units(16)).contains(ELLIPSIS));
    assert!(shorten_space_name("O", &units(17)).contains(ELLIPSIS));
}

#[test]
fn purity_deterministic() {
    // S9 — identical inputs, identical outputs (x2).
    assert_eq!(
        shorten_space_name("o", &units(20)),
        shorten_space_name("o", &units(20))
    );
}

#[test]
fn unit_truncate_20() {
    // S10 — 20 units: units[0..8] + ELLIPSIS + units[13..20]
    // ("13".."19").
    assert_eq!(
        shorten_space_name("o", &units(20)),
        format!("01234567{ELLIPSIS}13141516171819")
    );
}

#[test]
fn edge_empty_units() {
    // W3 — the empty-units edge at >16: all-empty units join
    // to "" on both sides → the output is the ELLIPSIS alone.
    let empties: Vec<String> = (0..17).map(|_| String::new()).collect();
    assert_eq!(shorten_space_name("o", &empties), ELLIPSIS.to_string());
}
