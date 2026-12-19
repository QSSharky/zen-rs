// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B389 (2026-12-20): backs queue Q3090 calculateFuzzyScore —
// original src/zen/urlbar/ZenUBActionsProvider.sys.mjs:293-350.
// Ground truth: probe b389_probe.js 15/15 (pins P1-P15). PURE over
// the inputs (no seams). DOMAIN: target = Option<&str> (the caller
// :265 prettyName || label undefined-нога); query = &str. Порядок
// аргументов структурно повторяет сигнатуру порта (класс B270
// закрыт).
#![forbid(unsafe_code)]

use rewritten_rust::zen::urlbar::calculate_fuzzy_score;

// P1 — the undefined target leg (the Option None — the falsy gate).
#[test]
fn behavioral_null_target() {
    assert_eq!(calculate_fuzzy_score(None, "abc"), 0);
}

// P2 — the empty query leg (the falsy gate — the DEAD :304-306
// branch RECORDED — the falsy gate catches "" first).
#[test]
fn behavioral_empty_query() {
    assert_eq!(calculate_fuzzy_score(Some("abc"), ""), 0);
}

// P3 — the length gate: queryLen > targetLen -> 0.
#[test]
fn behavioral_query_longer() {
    assert_eq!(calculate_fuzzy_score(Some("ab"), "abc"), 0);
}

// P4 — the EXACT match (case-insensitive): 1_000_000.
#[test]
fn behavioral_exact_match() {
    assert_eq!(calculate_fuzzy_score(Some("Firefox"), "firefox"), 1_000_000);
}

// P5 — the PREFIX: 100_000 + queryLen.
#[test]
fn behavioral_prefix() {
    assert_eq!(calculate_fuzzy_score(Some("firefox"), "fire"), 100_004);
}

// P6 — the exact-vs-prefix ORDERING: "fire"/"fire" -> the exact leg
// FIRST -> 1_000_000 (NOT 100_004).
#[test]
fn behavioral_exact_before_prefix() {
    assert_eq!(calculate_fuzzy_score(Some("fire"), "fire"), 1_000_000);
}

// P7 — the simple fuzzy (all query chars match): "xabc"/"abc" ->
// 10 + (10+20) + (10+40) = 90.
#[test]
fn behavioral_simple_fuzzy() {
    assert_eq!(calculate_fuzzy_score(Some("xabc"), "abc"), 90);
}

// P8 — the PARTIAL match: "abd"/"abc" -> queryIndex 2 !== 3 -> 0.
#[test]
fn behavioral_partial_match() {
    assert_eq!(calculate_fuzzy_score(Some("abd"), "abc"), 0);
}

// P9 — the INDEX-0 CONSECUTIVE QUIRK: "abc"/"ac" -> the first char
// gets the +20 consecutive bonus (the -1 collision): 45 + 9 = 54.
#[test]
fn behavioral_index0_consecutive_quirk() {
    assert_eq!(calculate_fuzzy_score(Some("abc"), "ac"), 54);
}

// P10 — the word-boundary SPACE: "file name"/"fn" -> 45 + 21 = 66.
#[test]
fn behavioral_word_boundary_space() {
    assert_eq!(calculate_fuzzy_score(Some("file name"), "fn"), 66);
}

// P11 — the word-boundary HYPHEN + UNDERSCORE: "a-b_c"/"bc" ->
// 25 + 24 = 49.
#[test]
fn behavioral_word_boundary_hyphen_underscore() {
    assert_eq!(calculate_fuzzy_score(Some("a-b_c"), "bc"), 49);
}

// P12 — the penalty CAP: "a" + 12 spaces + "c" / "ac" -> distance
// 13 -> min(12, 10) = 10: 45 + 15 = 60 (the uncapped would be 13).
#[test]
fn behavioral_penalty_cap() {
    assert_eq!(calculate_fuzzy_score(Some("a            c"), "ac"), 60);
}

// P13 — the case-insensitive fuzzy: "FirefoxFile"/"ff" -> 45 + 7 =
// 52.
#[test]
fn behavioral_case_insensitive_fuzzy() {
    assert_eq!(calculate_fuzzy_score(Some("FirefoxFile"), "ff"), 52);
}

// P14 — the equal-length mismatch: "ab"/"ba" -> the partial leg ->
// queryIndex 1 !== 2 -> 0.
#[test]
fn behavioral_equal_length_mismatch() {
    assert_eq!(calculate_fuzzy_score(Some("ab"), "ba"), 0);
}

// P15 — the single-char exact: "a"/"a" -> 1_000_000.
#[test]
fn behavioral_single_char_exact() {
    assert_eq!(calculate_fuzzy_score(Some("a"), "a"), 1_000_000);
}
