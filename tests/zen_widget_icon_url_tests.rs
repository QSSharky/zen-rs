// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#iconUrl(download)` — the leading-`#`
// private convention DROPPED (B171) —
// `src/zen/library/ZenLibraryWidget.sys.mjs:599-606` (Q1500 — size
// 8): the row icon-URL builder — WIDGET-SIDE BYTE-IDENTICAL TWIN of
// the section-side Q1554 port (sections/downloads_lifecycle.rs:303
// — decision 2026-12-20 A2). Citation: ZenLibraryWidget.sys.mjs:599
// — the queue row Q1500 (own line, exact, no range). Pins from
// probe b396_probe.js ICW1-ICW8 (Node v24 host-language
// reimplementation; NOT original-code runs). Import: the FULL
// module path (the B179 precedent — the canonical name collides
// with the section-side port; the parent level does NOT re-export
// either twin).
use rewritten_rust::zen::library::sections::downloads_lifecycle::icon_url as section_icon_url;
use rewritten_rust::zen::library::widget::icon_url;

/// The IN-TEST reference — an independent template model (the JS
/// truthiness rule is written HERE: non-empty → truthy).
fn ref_icon(path: &str, succeeded: bool) -> String {
    if path.is_empty() {
        return "moz-icon://.unknown?size=32".to_string();
    }
    let state = if succeeded { "&state=normal" } else { "" };
    format!("moz-icon://{path}?size=32{state}")
}

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_empty_path_unknown_literal() {
    // ICW1: the EMPTY path (the JS falsy; the host maps
    // null/undefined onto the EMPTY &str — the Q1497 widget
    // precedent) — the VERBATIM unknown-icon literal.
    assert_eq!(icon_url("", true), "moz-icon://.unknown?size=32");
    assert_eq!(icon_url("", false), "moz-icon://.unknown?size=32");
}

#[test]
fn unit_succeeded_suffix() {
    // ICW3: a present path + succeeded — the template with the
    // «&state=normal» suffix.
    assert_eq!(
        icon_url("/f/x.png", true),
        "moz-icon:///f/x.png?size=32&state=normal"
    );
}

#[test]
fn unit_failed_no_suffix() {
    // ICW4: a present path + NOT succeeded — the template WITHOUT
    // the suffix (the conditional leg answers the empty string).
    assert_eq!(icon_url("/f/x.png", false), "moz-icon:///f/x.png?size=32");
}

#[test]
fn unit_slash_path_truthy() {
    // ICW5: "/" is TRUTHY (JS: non-empty) — the template branch,
    // NOT the unknown icon.
    assert_eq!(icon_url("/", true), "moz-icon:///?size=32&state=normal");
}

#[test]
fn unit_path_verbatim_in_template() {
    // ICW6: the path rides VERBATIM into the template (spaces and
    // ampersands included — no encoding, no trimming).
    assert_eq!(
        icon_url("/a b&c.txt", false),
        "moz-icon:///a b&c.txt?size=32"
    );
}

#[test]
fn unit_succeeded_does_not_influence_guard() {
    // ICW1 witness: the guard branch answers the SAME literal for
    // BOTH succeeded values (the flag only shapes the suffix leg).
    let empty_true = icon_url("", true);
    let empty_false = icon_url("", false);
    assert_eq!(empty_true, empty_false);
    assert_eq!(empty_true, "moz-icon://.unknown?size=32");
}

#[test]
fn unit_literals_exact() {
    // ICW7: the three literal fragments are EXACT — «moz-icon://»
    // prefix, «?size=32» middle, «&state=normal» suffix.
    let out = icon_url("P", true);
    assert!(out.starts_with("moz-icon://"));
    assert!(out.contains("?size=32"));
    assert!(out.ends_with("&state=normal"));
}

#[test]
fn family_twin_byte_identical_answers() {
    // Family pin (the B169 twin lesson): the widget-side twin and
    // the section-side Q1554 port answer IDENTICALLY on the same
    // input (the JS bodies are byte-identical — the signatures
    // match too: the host-extract pair).
    for (path, succeeded) in [
        ("", true),
        ("", false),
        ("/f/x.png", true),
        ("/f/x.png", false),
        ("/", true),
        ("/a b&c.txt", false),
        ("/файл.png", true),
    ] {
        assert_eq!(
            section_icon_url(path, succeeded),
            icon_url(path, succeeded),
            "case path={path:?} succeeded={succeeded}"
        );
    }
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every input combination matches the independent
    // reference — stable answers, no drift (the i%2/i%3/i%5 spread
    // covers BOTH branches and the suffix leg).
    for i in 0..1000 {
        let path = if i % 3 == 0 { "" } else { "/p" };
        let succeeded = i % 2 == 0;
        let expect = ref_icon(path, succeeded);
        let actual = icon_url(path, succeeded);
        assert_eq!(actual, expect, "case {i}");
    }
}
