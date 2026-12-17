// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#previewClipboard(clipboard)` —
// `src/zen/spaces/ZenSpace.mjs:691` (Q2560): the single-line
// preview (JS-\s collapse + UTF-16-unit cap 200). Pins from probe
// b126_probe.js P5/P6/P7 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::{preview_clipboard, MAX_CLIPBOARD_PREVIEW};

/// The ECMAScript `\s` set, enumerated independently for the
/// reference side (spec list: WhiteSpace ∪ LineTerminator).
fn is_ws_ref(c: char) -> bool {
    matches!(
        c,
        '\t' | '\u{000B}'
            | '\u{000C}'
            | '\r'
            | '\n'
            | ' '
            | '\u{A0}'
            | '\u{FEFF}'
            | '\u{1680}'
            | '\u{2000}'
            ..='\u{200A}' | '\u{202F}' | '\u{205F}' | '\u{3000}' | '\u{2028}' | '\u{2029}'
    )
}

/// Independent reference (ZenSpace.mjs:692): run-skipping
/// algorithm — a different shape than the port's boundary
/// detection; same spec set.
fn reference(text: &str) -> String {
    let mut result = String::new();
    let mut iter = text.chars().peekable();
    while let Some(c) = iter.next() {
        if is_ws_ref(c) {
            while iter.peek().is_some_and(|n| is_ws_ref(*n)) {
                iter.next();
            }
            result.push(' ');
        } else {
            result.push(c);
        }
    }
    result
}

#[test]
fn unit_const_verbatim() {
    // P6e: MAX_CLIPBOARD_PREVIEW = 200 — the VERBATIM constant
    // port (ZenSpace.mjs:8).
    assert_eq!(MAX_CLIPBOARD_PREVIEW, 200);
}

#[test]
fn unit_collapse_runs() {
    // P5a: every run collapses to ONE space.
    assert_eq!(preview_clipboard("  a\t\tb\n\rc "), " a b c ");
}

#[test]
fn unit_leading_trailing_all_ws() {
    // P5b/P5c/P5d: leading run, trailing run, all-whitespace.
    assert_eq!(preview_clipboard("  ab"), " ab");
    assert_eq!(preview_clipboard("ab  "), "ab ");
    assert_eq!(preview_clipboard("   "), " ");
}

#[test]
fn unit_cap_200() {
    // P5e: the cap — 250 chars → 200 (substring(0, MAX)).
    let long = "x".repeat(250);
    assert_eq!(preview_clipboard(&long).len(), 200);
    let short = "x".repeat(199);
    assert_eq!(preview_clipboard(&short), short);
}

#[test]
fn unit_nel_not_whitespace() {
    // P5f: U+0085 NEL — White_Space property YES, JS \s NO: the
    // char STAYS (the hand set avoids the Rust-regex divergence).
    assert_eq!(preview_clipboard("a\u{85}b"), "a\u{85}b");
}

#[test]
fn unit_zwsp_not_whitespace() {
    // P5g: U+200B ZWSP — NOT \s: stays.
    assert_eq!(preview_clipboard("a\u{200b}b"), "a\u{200b}b");
}

#[test]
fn unit_nbsp_feff_ls_are_whitespace() {
    // P5h/P5i/P5j: NBSP, ZWNBSP (FEFF) and LS (U+2028) ARE \s —
    // each collapses with a neighbour run.
    assert_eq!(preview_clipboard("a\u{a0}b"), "a b");
    assert_eq!(preview_clipboard("a\u{feff}b"), "a b");
    assert_eq!(preview_clipboard("a\u{2028}b"), "a b");
}

#[test]
fn unit_utf16_units_not_chars() {
    // P5k QUIRK: the cap counts UTF-16 CODE UNITS — an astral
    // char is TWO units: 200 units = 100 emoji (chars ≠ units).
    let emoji = "🎉".repeat(150);
    let previewed = preview_clipboard(&emoji);
    assert_eq!(previewed.chars().count(), 100);
    // A MID-PAIR cut: 199 BMP chars + 1 emoji = 201 units — the
    // cap at 200 splits the surrogate pair → lone surrogate →
    // U+FFFD (JS keeps the lone surrogate — display-equivalent,
    // FINDINGS).
    let midcut = preview_clipboard(&format!("{}🎉", "x".repeat(199)));
    assert!(midcut.ends_with('\u{FFFD}'));
    assert_eq!(midcut.chars().count(), 200);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The run-skipping reference over the BMP domain (units =
    // chars there; the astral leg is pinned separately).
    let long = "x".repeat(300);
    for text in [
        "  a\t\tb\n\rc ",
        "  ab",
        "ab  ",
        "   ",
        "",
        "plain",
        "a\u{a0}b\u{2007}c",
        "https://example.com  \t x",
        long.as_str(),
    ] {
        let got = preview_clipboard(text);
        let expected = reference(text);
        // The cap applies on BOTH sides (BMP: units = chars).
        let expected: String = expected.chars().take(MAX_CLIPBOARD_PREVIEW).collect();
        assert_eq!(got, expected, "text={text:?}");
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P7: 1000 calls — the identical output each time.
    let long = "x".repeat(250);
    for i in 0..1000 {
        let text = if i % 2 == 0 { "  a  b " } else { long.as_str() };
        let first = preview_clipboard(text);
        let second = preview_clipboard(text);
        assert_eq!(first, second, "i={i}");
    }
}

#[test]
fn security_no_surface() {
    // The clipboard text is inert DATA: collapsed and capped,
    // never interpreted; hostile content travels verbatim.
    let hostile = "<script>alert(1)</script>";
    assert_eq!(preview_clipboard(hostile), hostile);
    let injection = "a;b//c";
    assert_eq!(preview_clipboard(injection), injection);
}
