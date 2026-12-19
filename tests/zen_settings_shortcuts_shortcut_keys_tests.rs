// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B381 (2026-12-20): backs queue Q2276 shortcutKeys — original
// src/zen/settings/sections/ZenSettingsShortcuts.mjs:410-430.
// Ground truth: probe b381_probe.js 14/14 (pins P1-P14 — the probe
// CAUGHT two mirror-math errors of mine on P11/P12: the splice
// two-element LOSS is the general rule). The modifier glyphs ride
// \u escapes (U+2303 control, U+2325 alt, U+21E7 shift, U+2318
// command) — ASCII source bytes, the links_ops precedent. PURE —
// no seams.
#![forbid(unsafe_code)]

// Clean-room unit under test: `shortcut_keys` + the glyph constant —
// zen/settings/shortcuts_ops.rs. Порядок аргументов структурно
// повторяет сигнатуру порта (класс B270 закрыт).
use rewritten_rust::zen::settings::shortcuts_ops::shortcut_keys;
use rewritten_rust::zen::settings::shortcuts_ops::K_MODIFIER_SYMBOLS;

// The four macOS modifier glyphs (U+2303 U+2325 U+21E7 U+2318),
// spelled by codepoint so the test source stays ASCII.
const GLYPH_CONTROL: char = '\u{2303}';
const GLYPH_ALT: char = '\u{2325}';
const GLYPH_SHIFT: char = '\u{21e7}';
const GLYPH_COMMAND: char = '\u{2318}';

// C1 — the constant is the ORIGINAL codepoint sequence, VERBATIM.
#[test]
fn behavioral_modifier_glyphs_constant() {
    assert_eq!(K_MODIFIER_SYMBOLS, "\u{2303}\u{2325}\u{21e7}\u{2318}");
    assert!(K_MODIFIER_SYMBOLS.contains(GLYPH_CONTROL));
    assert!(K_MODIFIER_SYMBOLS.contains(GLYPH_ALT));
    assert!(K_MODIFIER_SYMBOLS.contains(GLYPH_SHIFT));
    assert!(K_MODIFIER_SYMBOLS.contains(GLYPH_COMMAND));
    assert_eq!(K_MODIFIER_SYMBOLS.chars().count(), 4);
}

// P1 — empty string: the falsy guard returns [].
#[test]
fn behavioral_empty() {
    assert!(shortcut_keys("").is_empty());
}

// P2 — single char, no plus: the while gate (length > 1) fails; the
// whole string is one key.
#[test]
fn behavioral_single_char() {
    assert_eq!(shortcut_keys("a"), vec!["a".to_string()]);
}

// P3 — "+" ALONE: includes is true but length is 1 → the no-plus
// path → ["+"].
#[test]
fn behavioral_plus_alone() {
    assert_eq!(shortcut_keys("+"), vec!["+".to_string()]);
}

// P4 — plain "ctrl+delete": split; the last part is NOT "" → no
// splice; both parts survive the filter.
#[test]
fn behavioral_plain_plus() {
    assert_eq!(shortcut_keys("ctrl+delete"), vec!["ctrl", "delete"]);
}

// P5 — TRAILING-PLUS LOSS quirk: "ctrl+delete+" → parts ["ctrl",
// "delete", ""] → the splice deletes the LAST TWO parts and inserts
// "+" → ["ctrl", "+"] — the real key before the trailing "+" is LOST
// (VERBATIM mirror, NOT fixed).
#[test]
fn behavioral_trailing_plus_loss() {
    assert_eq!(shortcut_keys("ctrl+delete+"), vec!["ctrl", "+"]);
}

// P6 — "++": parts ["", "", ""] → the splice drops the last two →
// ["", "+"] → the filter drops "" → ["+"].
#[test]
fn behavioral_double_plus() {
    assert_eq!(shortcut_keys("++"), vec!["+".to_string()]);
}

// P7 — modifier-glyph peel: control+alt peeled one char each (both
// in the glyph set); "d" is not → the remainder "delete".
#[test]
fn behavioral_modifier_peel() {
    let input = format!("{GLYPH_CONTROL}{GLYPH_ALT}delete");
    assert_eq!(
        shortcut_keys(&input),
        vec![
            GLYPH_CONTROL.to_string(),
            GLYPH_ALT.to_string(),
            "delete".to_string()
        ]
    );
}

// P8 — no-plus, no glyph prefix: the string stays WHOLE ("c" is not
// a glyph).
#[test]
fn behavioral_no_prefix() {
    assert_eq!(shortcut_keys("ctrlaltdelete"), vec!["ctrlaltdelete"]);
}

// P9 — single glyph + rest.
#[test]
fn behavioral_single_glyph() {
    let input = format!("{GLYPH_COMMAND}x");
    assert_eq!(
        shortcut_keys(&input),
        vec![GLYPH_COMMAND.to_string(), "x".to_string()]
    );
}

// P10 — ASTRAL passthrough: a single astral char (one Rust char, two
// JS UTF-16 units) is NOT a glyph → the whole string is one key.
#[test]
fn behavioral_astral() {
    assert_eq!(shortcut_keys("\u{1F600}"), vec!["\u{1F600}".to_string()]);
}

// P11 — astral + plus: the split path ["\u{1F600}", ""] → the
// splice on a TWO-element array starts at 0 and deletes BOTH parts →
// ["+"] — the astral part is LOST too (the general rule: the part
// BEFORE the trailing "" is always the one deleted).
#[test]
fn behavioral_astral_plus_loss() {
    assert_eq!(shortcut_keys("\u{1F600}+"), vec!["+".to_string()]);
}

// P12 — "a+": the same two-element loss — the real part "a" is LOST.
#[test]
fn behavioral_a_plus_loss() {
    assert_eq!(shortcut_keys("a+"), vec!["+".to_string()]);
}

// P13 — repeated glyph: shift twice, then the peel stops at "d".
#[test]
fn behavioral_repeated_glyph() {
    let input = format!("{GLYPH_SHIFT}{GLYPH_SHIFT}delete");
    assert_eq!(
        shortcut_keys(&input),
        vec![
            GLYPH_SHIFT.to_string(),
            GLYPH_SHIFT.to_string(),
            "delete".to_string()
        ]
    );
}

// P14 — "+++": parts ["", "", "", ""] → the splice drops the last
// two → ["", "", "+"] → the filter → ["+"].
#[test]
fn behavioral_triple_plus() {
    assert_eq!(shortcut_keys("+++"), vec!["+".to_string()]);
}
