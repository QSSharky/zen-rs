// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get_workspace_icon` —
// zen/spaces/manager_getters.rs (B403). Pins from probe b403_probe.js
// 89/89 (IV1-IV12; Node v24 host-language reimplementation; NOT
// original-code runs). The gate: the DONE workspace_has_icon (icon &&
// icon !== "") → passthrough; the TRY leg (the FIRST GRAPHEME
// uppercased — the seam None = throw); the CATCH leg (the first CODE
// POINT — chars() — uppercased, optional-chained).
use rewritten_rust::zen::spaces::get_workspace_icon;
use rewritten_rust::zen::spaces::WorkspaceIconInput;

fn ws(icon: Option<&str>, name: &str) -> WorkspaceIconInput {
    WorkspaceIconInput {
        icon: icon.map(|s| s.to_string()),
        name: name.to_string(),
    }
}

#[test]
fn unit_icon_nonempty_passthrough() {
    // IV1: the icon non-empty → passthrough; the segmenter is NEVER
    // called (IV1b — the short-circuit).
    let mut seg_calls = 0;
    let r = get_workspace_icon(&ws(Some("my-icon"), "Alpha"), |name| {
        seg_calls += 1;
        Some(name.to_uppercase())
    });
    assert_eq!(r, Some("my-icon".to_string()));
    assert_eq!(seg_calls, 0);
}

#[test]
fn unit_icon_zero_string_truthy() {
    // IV9 (QUIRK): the icon "0" is TRUTHY in JS (the gate models
    // `icon && icon !== ""` only) → passthrough "0".
    let r = get_workspace_icon(&ws(Some("0"), "x"), |_| None);
    assert_eq!(r, Some("0".to_string()));
}

#[test]
fn unit_icon_empty_falls_to_try_leg() {
    // IV2: the icon "" → falsy → the try leg; the seam receives the
    // NAME ("Berlin") and its value is returned.
    let name_seen = std::cell::RefCell::new(String::new());
    let r = get_workspace_icon(&ws(Some(""), "Berlin"), |name| {
        *name_seen.borrow_mut() = name.to_string();
        Some("B".to_string())
    });
    assert_eq!(r, Some("B".to_string()));
    assert_eq!(*name_seen.borrow(), "Berlin");
}

#[test]
fn unit_icon_none_falls_to_try_leg() {
    // IV3: the icon undefined → the try leg ("Oslo" → "O").
    let r = get_workspace_icon(&ws(None, "Oslo"), |_| Some("O".to_string()));
    assert_eq!(r, Some("O".to_string()));
}

#[test]
fn unit_try_leg_first_grapheme_upper() {
    // IV4: the try leg — the FIRST GRAPHEME uppercased; the seam value
    // is the U+00DC witness (the port passes the try-leg value AS-IS).
    let r = get_workspace_icon(&ws(None, "umstand-x"), |_| Some("\u{DC}".to_string()));
    assert_eq!(r, Some("\u{DC}".to_string()));
}

#[test]
fn edge_try_throws_catch_codepoint() {
    // IV5: the try leg THROWS (seam None) → the catch leg — the first
    // CODE POINT uppercased ("hello" → "H").
    let r = get_workspace_icon(&ws(None, "hello"), |_| None);
    assert_eq!(r, Some("H".to_string()));
}

#[test]
fn edge_empty_name_catch_none() {
    // IV6: the EMPTY name + throw → Array.from("")[0] = undefined →
    // the optional chain yields undefined → None.
    let r = get_workspace_icon(&ws(None, ""), |_| None);
    assert_eq!(r, None);
}

#[test]
fn edge_empty_name_try_leg_none() {
    // IV6b: the EMPTY name via the segmenter leg — the try leg yields
    // nothing usable → the port returns None (the JS try leg throws or
    // yields undefined.segment → the catch → undefined).
    let r = get_workspace_icon(&ws(None, ""), |_| None);
    assert_eq!(r, None);
}

#[test]
fn unit_catch_codepoint_not_utf16_unit() {
    // IV7 (QUIRK): Array.from iterates CODE POINTS — the emoji U+1F600
    // is ONE element (a UTF-16 slice would split the surrogate pair).
    let r = get_workspace_icon(&ws(None, "\u{1F600}abc"), |_| None);
    assert_eq!(r, Some("\u{1F600}".to_string()));
}

#[test]
fn unit_catch_deseret_uppercase_mapping() {
    // IV8: the surrogate-pair code point U+10428 (Deseret small long i)
    // → toUpperCase U+10400 (Deseret capital long i) — the Rust
    // char::to_uppercase matches the JS witness.
    let r = get_workspace_icon(&ws(None, "\u{10428}abc"), |_| None);
    assert_eq!(r, Some("\u{10400}".to_string()));
}

#[test]
fn unit_catch_greek_omega_uppercase() {
    // IV11: the Greek lowercase U+03C9 → U+03A9 (the Unicode case
    // mapping, not ASCII — the Rust char::to_uppercase matches the JS
    // witness; the escapes keep this file CODE-clean).
    let r = get_workspace_icon(&ws(None, "\u{3C9}=x"), |_| None);
    assert_eq!(r, Some("\u{3A9}".to_string()));
}

#[test]
fn unit_math_alpha_identity_uppercase() {
    // IV12 (QUIRK): the Mathematical Alphanumeric Symbols are IDENTITY
    // under toUpperCase (Node ICU + Python unicodedata 15.0 + the Rust
    // cross-check agree): U+1D44E maps to itself.
    let r = get_workspace_icon(&ws(None, "\u{1D44E}x"), |_| None);
    assert_eq!(r, Some("\u{1D44E}".to_string()));
}

#[test]
fn behavioral_try_leg_value_wins_over_catch() {
    // The try-leg value (Some) is returned AS-IS — the catch leg does
    // NOT run when the seam succeeds.
    let r = get_workspace_icon(&ws(None, "x"), |_| Some("TRY".to_string()));
    assert_eq!(r, Some("TRY".to_string()));
}
