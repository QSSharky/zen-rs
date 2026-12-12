// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::boosts::on_picker_selection;

fn reference_on_picker_selection(css_selector: &str) -> (&'static str, Option<String>) {
    // Independent test reference for `onPickerSelection(cssSelector)`
    // (ZenBoostsChild.sys.mjs:318-320): one selection → exactly one
    // sendNotify("selector-picker-picked", cssSelector) — re-derived as a
    // returned tuple with an owned msg, a different code shape.
    ("selector-picker-picked", Some(css_selector.to_string()))
}

#[test]
fn unit_fixed_topic_and_selector_msg() {
    // Observed contract: exactly one dispatch with the fixed topic
    // "selector-picker-picked" and the selected cssSelector as msg. Owned
    // captures — the injected dispatch's argument lifetimes are universally
    // quantified, so borrowed args cannot be stored outside the closure.
    let mut calls: Vec<(String, Option<String>)> = Vec::new();
    on_picker_selection("#my-boost", |topic, msg| {
        calls.push((topic.to_string(), msg.map(str::to_string)));
    });
    assert_eq!(
        calls,
        vec![(
            "selector-picker-picked".to_string(),
            Some("#my-boost".to_string())
        )]
    );
}

#[test]
fn edge_empty_selector_and_repeated_selections() {
    // Empty selector is passed through verbatim (the original has no guard).
    let mut calls: Vec<(String, Option<String>)> = Vec::new();
    on_picker_selection("", |topic, msg| {
        calls.push((topic.to_string(), msg.map(str::to_string)));
    });
    assert_eq!(
        calls,
        vec![("selector-picker-picked".to_string(), Some(String::new()))]
    );
    // Repeated selections are independent — no dedup, no state.
    let mut count = 0usize;
    for _ in 0..3 {
        on_picker_selection("#x", |_, _| count += 1);
    }
    assert_eq!(count, 3);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let selectors = [
        "#my-boost",
        "",
        ".class > #id",
        "div[data-zen]",
        "a, b, c",
        "селектор-юникод",
        "selector-with-dashes_and_underscores",
    ];
    for sel in selectors {
        let mut captured: Option<(String, Option<String>)> = None;
        on_picker_selection(sel, |topic, msg| {
            captured = Some((topic.to_string(), msg.map(str::to_string)));
        });
        let (ref_topic, ref_msg) = reference_on_picker_selection(sel);
        let (topic, msg) = captured.map_or_else(|| (String::new(), None), |c| c);
        assert_eq!(topic, ref_topic, "topic mismatch for {sel:?}");
        assert_eq!(msg, ref_msg, "msg mismatch for {sel:?}");
    }
}

#[test]
fn security_css_selector_is_plain_data() {
    // Inert payloads (labels, never executed): the selector flows out as
    // plain data in the injected dispatch argument. The unit performs no
    // querySelector, no DOM access, no FFI, no command execution, no panic.
    let mut calls: Vec<(String, Option<String>)> = Vec::new();
    on_picker_selection("<script>alert(1)</script>", |t, m| {
        calls.push((t.to_string(), m.map(str::to_string)));
    });
    on_picker_selection("javascript:alert(1)", |t, m| {
        calls.push((t.to_string(), m.map(str::to_string)));
    });
    on_picker_selection("; rm -rf /", |t, m| {
        calls.push((t.to_string(), m.map(str::to_string)));
    });
    assert_eq!(
        calls,
        vec![
            (
                "selector-picker-picked".to_string(),
                Some("<script>alert(1)</script>".to_string())
            ),
            (
                "selector-picker-picked".to_string(),
                Some("javascript:alert(1)".to_string())
            ),
            (
                "selector-picker-picked".to_string(),
                Some("; rm -rf /".to_string())
            ),
        ]
    );
}
