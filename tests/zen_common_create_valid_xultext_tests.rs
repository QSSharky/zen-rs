// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `create_valid_xultext` (Q0820 —
// ZenUIManager.mjs:657) — ui_text.rs. XML/XUL text-content escaping
// (`&`→`&amp;`, `<`→`&lt;`, `>`→`&gt;`, `&` FIRST). The port is pure
// (zero deps / zero state / zero seams), so the tests call it directly
// (no `run_` seam helper / no RefCell — the B270 argument-order class
// does not apply to a 1-arg pure fn). Probe b378_probe.js 12/12 (E1-E12)
// witnesses the JS contract these Rust tests mirror. NAMING QUIRK:
// the audit canonical_name("createValidXULText") = `create_valid_xultext`
// — the `([a-z0-9])([A-Z])` split does NOT break the XUL+Text acronym
// boundary (L→T are BOTH upper) — so the Rust name mirrors the CANONICAL
// form, not the prettier `create_valid_xul_text`.
use rewritten_rust::zen::common::create_valid_xultext;

/// Independent reference model: a CHAR-BY-CHAR escape — a distinct
/// code path from the port's three chained `str::replace` calls. Each
/// original special char is escaped EXACTLY ONCE (the escape strings
/// ride as units, so their `&` is never re-escaped) — equivalent to the
/// port's `&`-first order. Cross-validates the port (behavioral).
fn reference_escape(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(c),
        }
    }
    out
}

#[test]
fn unit_escapes_ampersand() {
    // E1: the basic & → &amp; leg.
    assert_eq!(create_valid_xultext("a&b"), "a&amp;b");
}

#[test]
fn unit_escapes_lt() {
    // E2: the < → &lt; leg.
    assert_eq!(create_valid_xultext("a<b"), "a&lt;b");
}

#[test]
fn unit_escapes_gt() {
    // E3: the > → &gt; leg.
    assert_eq!(create_valid_xultext("a>b"), "a&gt;b");
}

#[test]
fn unit_escapes_all_three_mixed() {
    // E4: all three in one string.
    assert_eq!(create_valid_xultext("<a&b>"), "&lt;a&amp;b&gt;");
}

#[test]
fn unit_order_amp_first_is_critical() {
    // E5 — THE critical order witness: `&` is escaped FIRST, so the
    // `&` inside the `&lt;` replacement is NOT re-escaped. `"<&"` →
    // `"&lt;&amp;"`. A `<`-first order would instead yield
    // `"&amp;lt;&amp;"` (the `&` of `&lt;` re-escaped) — the port
    // must NOT do that.
    assert_eq!(create_valid_xultext("<&"), "&lt;&amp;");
    // The reverse order "<&" with & escaped first is symmetric: "<&"
    // and "&<" both escape the & once and the < once.
    assert_eq!(create_valid_xultext("&<"), "&amp;&lt;");
}

#[test]
fn edge_empty_string_maps_to_empty() {
    // E6: the empty input is the empty output (no replacement fires).
    assert_eq!(create_valid_xultext(""), "");
}

#[test]
fn unit_plain_text_passthrough() {
    // E7: a string with no special chars rides VERBATIM.
    assert_eq!(create_valid_xultext("abc"), "abc");
    assert_eq!(create_valid_xultext("hello world 123"), "hello world 123");
}

#[test]
fn edge_not_idempotent() {
    // E8: the escape is NOT idempotent — the `&` inside an already-
    // escaped `"&amp;"` re-escapes to `"&amp;amp;"`. This mirrors the
    // JS (a second pass would escape the `&` of `&amp;` again).
    assert_eq!(create_valid_xultext("&amp;"), "&amp;amp;");
}

#[test]
fn unit_multiple_ampersands_each_escaped() {
    // E9: every `&` is escaped (the /g mirror — Rust `str::replace`).
    assert_eq!(create_valid_xultext("&&"), "&amp;&amp;");
    assert_eq!(create_valid_xultext("& & &"), "&amp; &amp; &amp;");
}

#[test]
fn edge_adjacent_lt_gt() {
    // E10: adjacent `<` `>` each escape.
    assert_eq!(create_valid_xultext("<>"), "&lt;&gt;");
}

#[test]
fn unit_quotes_are_not_escaped() {
    // E11: this is TEXT-CONTENT escaping, NOT attribute escaping —
    // quotes (`"` and `'`) are NOT touched.
    assert_eq!(create_valid_xultext("\"'"), "\"'");
    assert_eq!(create_valid_xultext("say \"hi\""), "say \"hi\"");
}

#[test]
fn behavioral_unicode_verbatim() {
    // E12: unicode rides VERBATIM while `&`/`<`/`>` escape.
    assert_eq!(create_valid_xultext("п & <"), "п &amp; &lt;");
    assert_eq!(create_valid_xultext("→ & ←"), "→ &amp; ←");
}

#[test]
fn behavioral_matches_reference_model() {
    // Cross-validation against the independent char-by-char reference
    // model on a spread of tricky inputs (order, idempotence, mixes).
    for input in [
        "",
        "a&b",
        "<&",
        "&<",
        "&amp;",
        "&lt;&gt;",
        "<a&b>",
        "&&&",
        "п & < → >",
        "no specials here",
        "<<>>&&",
        "&",
        "<",
        ">",
    ] {
        assert_eq!(
            create_valid_xultext(input),
            reference_escape(input),
            "input={input:?}"
        );
    }
}

#[test]
fn purity_deterministic() {
    // Pure fn: the same input yields the same output on every call
    // (no hidden state / no global mutation).
    let once = create_valid_xultext("<a&b>");
    for _ in 0..1000 {
        assert_eq!(create_valid_xultext("<a&b>"), once);
    }
}
