// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::boosts::is_safe_shared_selector;

/// Independent test reference for `isSafeSharedSelector`
/// (ZenBoostsManager.sys.mjs:942-944): JS `!!selector.trim() &&
/// !/[{}]/.test(selector)` re-derived with a different decomposition —
/// "some non-whitespace char exists" AND "every char is brace-free".
fn reference_is_safe_shared_selector(selector: &str) -> bool {
    let nonempty_after_trim = selector.chars().any(|c| !c.is_whitespace());
    let brace_free = selector.chars().all(|c| c != '{' && c != '}');
    nonempty_after_trim && brace_free
}

#[test]
fn unit_nonempty_brace_free_selector_accepted() {
    // ZenBoostsManager.sys.mjs:942-944 (Q0568, JSDoc `:935-941`): a
    // somebody-else's selector that is non-empty after trim and carries no
    // brace character may go in front of a rule block.
    for selector in [
        "div",
        "#main",
        ".cls",
        "a > b",
        "a b",
        "  spaced  ",
        "[data-x='y']",
    ] {
        assert!(
            is_safe_shared_selector(selector),
            "{selector:?} must be safe"
        );
    }
}

#[test]
fn edge_empty_and_whitespace_only_rejected() {
    // ZenBoostsManager.sys.mjs:943 `!!selector.trim()`: the empty string
    // and pure-whitespace strings are falsy after trim. U+0000 is NOT
    // whitespace (JS WhiteSpace nor Unicode White_Space), so it survives
    // trim and the selector is accepted on both sides.
    for selector in ["", " ", "\t", "\n", "\r\n ", "\u{000B}", "\u{000C}"] {
        assert!(
            !is_safe_shared_selector(selector),
            "{selector:?} must be rejected"
        );
    }
    assert!(is_safe_shared_selector("\u{0}"));
}

#[test]
fn edge_brace_rejection_domain() {
    // ZenBoostsManager.sys.mjs:943 `!/[{}]/.test(selector)`: the regex
    // character class matches a literal `{` or `}` anywhere; one occurrence
    // anywhere in the string rejects it, however embedded.
    for selector in ["{", "}", "a{", "}a", "a{}b", "{a}", "(a{b})", "a b {c d} e"] {
        assert!(
            !is_safe_shared_selector(selector),
            "{selector:?} must be rejected"
        );
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // ZenBoostsManager.sys.mjs:942-944 corpus parity against the
    // independently decomposed reference (unicode, mixed braces and
    // whitespace, CSS-shaped selectors).
    let corpus = [
        "",
        " ",
        "a",
        "div",
        "#main",
        ".cls",
        "a > b",
        "  spaced  ",
        "a{b}",
        "{",
        "}",
        "a{}",
        "}a{",
        "a b{c",
        "привет",
        "🎨emoji",
        "a\u{FEFF}b",
        "\u{FEFF}a",
        "[data-x='y']",
        "a\tb",
    ];
    for selector in corpus {
        assert_eq!(
            is_safe_shared_selector(selector),
            reference_is_safe_shared_selector(selector),
            "mismatch for {selector:?}"
        );
    }
}

#[test]
fn security_injection_shaped_inputs_bool_only_no_panic() {
    // ZenBoostsManager.sys.mjs:942-944: the port interprets the selector
    // as an opaque string and returns a bool only — script/URL/command
    // shapes are inert data; no DOM, no eval, no panic path.
    for selector in [
        "<script>alert(1)</script>",
        "javascript:alert(1)",
        "; rm -rf /",
        "url(javascript:alert(1))",
        "expression(alert(1))",
        "a{ }",
    ] {
        let _ = is_safe_shared_selector(selector);
    }
    // The brace-free injection shapes are accepted as data (the contract
    // is brace-presence only, `:943`).
    assert!(is_safe_shared_selector("<script>alert(1)</script>"));
}

#[test]
fn purity_and_consumer_filter_contract() {
    // ZenBoostsManager.sys.mjs:900-904: the consumer filters the shared
    // `zapSelectors`/`focusSelectors` lists with the predicate — order
    // preserving, count = accepted number. The port is pure: repeated
    // calls on the same input are stable.
    let selectors = ["div", "a{b}", "#main", "", ".x", "}", "p > q"];
    let filtered: Vec<&str> = selectors
        .iter()
        .copied()
        .filter(|s| is_safe_shared_selector(s))
        .collect();
    assert_eq!(filtered, vec!["div", "#main", ".x", "p > q"]);
    for _ in 0..5 {
        let again: Vec<&str> = selectors
            .iter()
            .copied()
            .filter(|s| is_safe_shared_selector(s))
            .collect();
        assert_eq!(again, filtered);
    }
}

#[test]
fn family_quirk_pin_zwnbsp_trim_divergence() {
    // Quirk recorded, not fixed (FINDINGS B078): JS `trim()` treats U+FEFF
    // (ZWNBSP) as WhiteSpace, Rust `trim()` does not (Unicode
    // White_Space property excludes it). A ZWNBSP-only selector is
    // falsy in JS but survives Rust trim — the Rust side is pinned here.
    assert!(is_safe_shared_selector("\u{FEFF}"));
    // Mixed content is unaffected: real non-whitespace chars dominate.
    assert!(is_safe_shared_selector("\u{FEFF}div"));
}
