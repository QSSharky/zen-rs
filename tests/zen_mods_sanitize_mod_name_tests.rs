// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `sanitizeModName` —
// `src/zen/mods/ZenMods.mjs:407` (Q2019 — size 4, the ZenMods
// «mod-theme naming» pair). Citation: ZenMods.mjs:407 — the queue
// row Q2019 (own line, exact — the B348 self-citation discipline:
// NO sibling file:line cites). The two regexes (WHITESPACE_RE
// /\s/g, NON_NAME_RE /[^A-Za-z_-]+/g — ZenMods.mjs:11-12) ride
// VERBATIM; the port shape is Option<&str> (the optional-chaining
// quirk leg — the QUESTIONS.md record). Pins from probe
// b349_probe.js SN1–SN11 (Node v24 host-language reimplementation;
// NOT original-code runs).
use rewritten_rust::zen::mods::lib::sanitize_mod_name;

fn run_sanitize_mod_name(a_name: Option<&str>) -> String {
    sanitize_mod_name(a_name)
}

#[test]
fn unit_basic_whitespace_to_hyphen() {
    // SN1: the basic shape — whitespace to hyphen, CASE PRESERVED
    // (no toLowerCase in the original).
    assert_eq!(run_sanitize_mod_name(Some("My Mod")), "theme-My-Mod");
}

#[test]
fn quirk_digits_stripped() {
    // SN2: the DIGITS-STRIPPED quirk — NON_NAME_RE excludes 0-9,
    // so every digit dies (the original keeps no digit filter —
    // the class simply lacks them).
    assert_eq!(run_sanitize_mod_name(Some("Mod2")), "theme-Mod");
}

#[test]
fn unit_hyphen_underscore_survive() {
    // SN3: hyphen + underscore SURVIVE (the allowed class
    // [A-Za-z_-] — the only non-alphanumeric characters that do).
    assert_eq!(run_sanitize_mod_name(Some("a-b_c")), "theme-a-b_c");
}

#[test]
fn quirk_none_theme_undefined() {
    // SN4: the OPTIONAL-CHAINING quirk — null/undefined short-circuits
    // BOTH hops and the template stringifies `undefined` — the None
    // leg answers "theme-undefined" (the Option<&str> port shape).
    assert_eq!(run_sanitize_mod_name(None), "theme-undefined");
}

#[test]
fn unit_empty_string() {
    // SN5: the empty string — "theme-" (empty is NOT nullish: both
    // hops run on it and produce nothing).
    assert_eq!(run_sanitize_mod_name(Some("")), "theme-");
}

#[test]
fn unit_all_whitespace() {
    // SN6: an all-whitespace name — each whitespace char becomes a
    // hyphen (2 spaces + tab = 3), and hyphens survive the strip.
    assert_eq!(run_sanitize_mod_name(Some("  \t")), "theme----");
}

#[test]
fn unit_punctuation_stripped() {
    // SN7: punctuation runs are stripped (dot, comma — outside the
    // allowed class).
    assert_eq!(run_sanitize_mod_name(Some("a.b,c")), "theme-abc");
}

#[test]
fn quirk_run_collapse() {
    // SN8: a CONSECUTIVE special run collapses to ONE removal (the
    // `+` quantifier of NON_NAME_RE — "a..b" loses the whole "..").
    assert_eq!(run_sanitize_mod_name(Some("a..b")), "theme-ab");
}

#[test]
fn unit_mixed_tail() {
    // SN9: the mixed name — the space becomes a hyphen, the trailing
    // "2!" run (digit + punctuation) strips as ONE.
    assert_eq!(run_sanitize_mod_name(Some("My Mod 2!")), "theme-My-Mod-");
}

#[test]
fn quirk_cyrillic_stripped_hyphen_survives() {
    // SN10: cyrillic (the established set) is NOT in [A-Za-z_-] —
    // both words strip; the ASCII hyphen between them SURVIVES —
    // "theme-" prefix + "-" = "theme--".
    assert_eq!(run_sanitize_mod_name(Some("Мод-тест")), "theme--");
}

#[test]
fn purity_1000_deterministic() {
    // SN11: x1000 — deterministic; the digit suffix is ALWAYS
    // stripped (the digits-quirk holds at every iteration).
    for i in 0..1000 {
        assert_eq!(
            run_sanitize_mod_name(Some(&format!("name {i}"))),
            "theme-name-",
            "nondeterministic at i={i}"
        );
    }
}
