// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B388 (2026-12-20): backs queue Q2014 compareVersions — original
// src/zen/mods/ZenMods.mjs:292-319. Ground truth: probe b388_probe.js
// 15/15 (pins P1-P15). PURE over the inputs (the string leg — the
// object-branch in-place mutation of the CALLER array is RECORDED,
// not modelled — QUESTIONS B388). Порядок аргументов структурно
// повторяет сигнатуру порта (класс B270 закрыт).
#![forbid(unsafe_code)]

use rewritten_rust::zen::mods::compare_versions;

// P1 — EQUAL versions: every component loose-equal -> the loop
// finishes -> false (NEVER true without the numeric < leg).
#[test]
fn behavioral_equal_versions() {
    assert!(!compare_versions("1.0.0", "1.0.0"));
}

// P2 — v1 < v2 at the LAST component: the numeric < leg fires.
#[test]
fn behavioral_less_at_last() {
    assert!(compare_versions("1.0.0", "1.0.1"));
}

// P3 — v1 > v2: the < leg false; the != leg (two strings "1" vs
// "0") breaks -> false.
#[test]
fn behavioral_greater() {
    assert!(!compare_versions("1.0.1", "1.0.0"));
}

// P4 — LENGTH padding (v1 SHORTER): the undefined leg substitutes
// NUMBER 0: 0 < 1 -> TRUE.
#[test]
fn behavioral_padding_less() {
    assert!(compare_versions("1.0", "1.0.1"));
}

// P5 — LENGTH padding (v1 LONGER): 1 < 0 false; the "1" vs the
// substituted 0 COERCES (1 != 0) -> break -> false.
#[test]
fn behavioral_padding_greater() {
    assert!(!compare_versions("1.0.1", "1.0"));
}

// P6 — padding vs "0" STRING: the substituted 0 == "0" (the
// coercion: Number("0") == 0) -> equal -> the loop finishes ->
// FALSE (the zero-substitution quirk).
#[test]
fn behavioral_padding_vs_zero_string() {
    assert!(!compare_versions("1.0", "1.0.0"));
}

// P7 — the EMPTY segment vs "0" string: BOTH strings — the string
// compare "" != "0" BREAKS -> false (the divergence from P6: the
// string "" is NOT coerced here — the two-strings leg).
#[test]
fn behavioral_empty_vs_zero() {
    assert!(!compare_versions("1..2", "1.0.2"));
}

// P8 — the NON-NUMERIC segment: NaN < 1 false; "abc" != "1" (two
// strings) breaks -> false (the NaN leg).
#[test]
fn behavioral_nan_segment() {
    assert!(!compare_versions("abc", "1"));
}

// P9 — IDENTICAL non-numeric segments: the string compare continues
// through the NaN-equal leg -> false.
#[test]
fn behavioral_nan_equal() {
    assert!(!compare_versions("x.y", "x.y"));
}

// P10 — the NEGATIVE segment: -1 < 0 -> TRUE (the sign leg of the
// grammar).
#[test]
fn behavioral_negative_segment() {
    assert!(compare_versions("-1", "0"));
}

// P11 — FIRST-difference-wins: 1 < 2 at i=0 -> TRUE (the later
// components never examined).
#[test]
fn behavioral_first_difference_wins() {
    assert!(compare_versions("1.9", "2.0"));
}

// P12 — the reverse: 2 < 1 false; "2" != "1" breaks -> false.
#[test]
fn behavioral_first_difference_lose() {
    assert!(!compare_versions("2.0", "1.9"));
}

// P13 — the TRAILING empty segment vs the padding: "" vs the
// substituted 0 COERCES (0 == 0) -> equal -> false (the trailing-dot
// quirk: "1.0." behaves as "1.0").
#[test]
fn behavioral_trailing_dot() {
    assert!(!compare_versions("1.0.", "1.0"));
}

// P14 — NUMERIC-not-LEXICOGRAPHIC: 10 < 9 false; "10" != "9" breaks
// -> false (the lexicographic < would answer TRUE — the < leg is
// NUMERIC).
#[test]
fn behavioral_numeric_not_lexicographic() {
    assert!(!compare_versions("1.10", "1.9"));
}

// P15 — the EMPTY string vs the EMPTY string: [""] both — 0 < 0
// false; "" == "" continues -> false.
#[test]
fn behavioral_empty_both() {
    assert!(!compare_versions("", ""));
}
