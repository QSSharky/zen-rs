// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B360 (2026-12-19): backs queue Q2246 triggerDisplay — original
// src/zen/settings/sections/ZenSettingsLinks.mjs:67. Ground
// truth: probe b360_probe.js 27/27 (pins T1-T14). The center
// sibling (Q1776) is name-only (the B348 self-citation
// discipline). The Mac glyphs ride the ESCAPE form (the deepscan
// lesson — the literals never appear in the source).
#![forbid(unsafe_code)]

use rewritten_rust::zen::settings::links_ops::trigger_display;

#[test]
fn unit_single_shift() {
    // T1 — the single-shift special case (non-Mac): "Shift".
    assert_eq!(trigger_display("shift", false), Some("Shift".to_string()));
}

#[test]
fn unit_single_shift_mac() {
    // T2 — the special case on MAC: STILL the Latin "Shift"
    // (NOT the Mac glyph — VERBATIM).
    assert_eq!(trigger_display("shift", true), Some("Shift".to_string()));
}

#[test]
fn unit_combo() {
    // T3 — the combo (non-Mac): map order ctrl, shift.
    assert_eq!(
        trigger_display("ctrl+shift", false),
        Some("Ctrl+Shift".to_string())
    );
}

#[test]
fn behavioral_combo_mac() {
    // T4 — the combo on MAC: the glyphs CONCATENATE (the empty
    // join — the escape form; the literals never ride the source).
    assert_eq!(
        trigger_display("ctrl+shift", true),
        Some("\u{2303}\u{21e7}".to_string())
    );
}

#[test]
fn unit_accel_non_mac() {
    // T5 — the accel substitution (non-Mac): accel -> ctrl.
    assert_eq!(trigger_display("accel", false), Some("Ctrl".to_string()));
}

#[test]
fn unit_accel_mac() {
    // T6 — the accel substitution (Mac): accel -> meta -> the
    // glyph (the escape form).
    assert_eq!(trigger_display("accel", true), Some("\u{2318}".to_string()));
}

#[test]
fn unit_case_insensitive() {
    // T7 — case-insensitivity: CTRL+SHIFT -> "Ctrl+Shift".
    assert_eq!(
        trigger_display("CTRL+SHIFT", false),
        Some("Ctrl+Shift".to_string())
    );
}

#[test]
fn unit_trim() {
    // T8 — per-key trim: " ctrl + shift " -> "Ctrl+Shift".
    assert_eq!(
        trigger_display(" ctrl + shift ", false),
        Some("Ctrl+Shift".to_string())
    );
}

#[test]
fn unit_unknown_null() {
    // T9 — the unknown key: None (the JS null).
    assert_eq!(trigger_display("ctrl+foo", false), None);
}

#[test]
fn edge_empty_value() {
    // T10 — the empty value: "" splits to [""] -> unknown -> None.
    assert_eq!(trigger_display("", false), None);
}

#[test]
fn behavioral_duplicates_collapse() {
    // T11 — duplicates collapse (the map iteration dedupes).
    assert_eq!(
        trigger_display("ctrl+ctrl", false),
        Some("Ctrl".to_string())
    );
}

#[test]
fn behavioral_map_order() {
    // T12 — the input order is irrelevant: meta+alt -> the map
    // order (alt before meta).
    assert_eq!(
        trigger_display("meta+alt", false),
        Some("Alt+Meta".to_string())
    );
}

#[test]
fn behavioral_prototype_guard() {
    // T13 — the RECORDED QUIRK (not mirrored): the port's guard
    // is OWN-KEYS — "constructor" answers None (the JS `in` would
    // pass it via the prototype chain into the empty join —
    // unrealistic domain, FINDINGS record).
    assert_eq!(trigger_display("constructor", false), None);
}

#[test]
fn behavioral_double_shift() {
    // T15 (contract-derived, stricter than the probe) — the
    // double shift: len 2 -> NOT the single special case -> the
    // map path answers "Shift" (the same string, different leg).
    assert_eq!(
        trigger_display("shift+shift", false),
        Some("Shift".to_string())
    );
}

#[test]
fn purity_deterministic() {
    // T14 — purity: identical inputs, identical outputs (x2).
    let run = || trigger_display("ctrl+shift", false);
    let expected = Some("Ctrl+Shift".to_string());
    assert_eq!(run(), expected);
    assert_eq!(run(), run());
}
