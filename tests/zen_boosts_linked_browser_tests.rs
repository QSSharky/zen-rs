// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get linkedBrowser()` —
// `src/zen/boosts/ZenBoostsEditor.mjs:86` (Q0451): the `??` selection
// — the FIRST non-nullish of (editorWindow.browser, the
// openerWindow.gBrowser.selectedTab.linkedBrowser chain) wins; the
// generic <B> carrier stands for the MozBrowser element (DOM
// infrastructure deferred). Probe pins (/tmp/opencode/b102_probe.js
// P4/P5; Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::boosts::linked_browser;

#[test]
fn unit_first_non_nullish_wins() {
    // Probe P4a: the first value present — returned as-is (the
    // fallback chain is caller-side and untouched by the port body).
    let browser = String::from("editor-browser");
    let got = linked_browser(Some(browser.clone()), String::from("selected"));
    assert_eq!(got, browser);
}

#[test]
fn unit_null_falls_through() {
    // Probe P4b: None (the JS null/undefined stand-in) — the fallback
    // value is returned.
    let got = linked_browser::<String>(None, String::from("selected"));
    assert_eq!(got, "selected");
}

#[test]
fn edge_falsy_but_present_kept() {
    // Probe P5: `??` KEEPS falsy-but-non-nullish values — Some(0) is
    // returned, NOT the fallback (contrast `||`).
    assert_eq!(linked_browser(Some(0i64), 999i64), 0);
    let empty = String::new();
    assert_eq!(
        linked_browser(Some(empty.clone()), String::from("fb")),
        empty
    );
}

#[test]
fn edge_fallback_value_verbatim() {
    // The fallback carrier flows byte-for-byte when selected (a
    // structured value — the port performs no member access).
    let fb: Vec<String> = vec!["a".to_string(), "b".to_string()];
    let got = linked_browser(None, fb.clone());
    assert_eq!(got, fb);
}

#[test]
fn family_pin_generic_carrier_instantiations() {
    // The <B> carrier instantiates across shapes (i64, String, Vec) —
    // no concrete type is fabricated by the port.
    assert_eq!(linked_browser(Some(7i64), 0i64), 7);
    assert_eq!(linked_browser(None, String::from("s")), "s");
    assert_eq!(linked_browser(Some(vec![1u8]), vec![2u8]), vec![1u8]);
}

#[test]
fn purity_repeated_calls_stateless() {
    // The function is stateless: identical inputs give identical
    // outputs across repeats.
    for _ in 0..3 {
        assert_eq!(linked_browser(Some(1i64), 2i64), 1);
        assert_eq!(linked_browser::<i64>(None, 2), 2);
    }
}

#[test]
fn security_thousand_alternations() {
    // 1000 alternating Some/None calls — total, no crash.
    let mut firsts = 0usize;
    let mut falls = 0usize;
    for k in 0..1000usize {
        let got = if k % 2 == 0 {
            linked_browser(Some(k), 0usize)
        } else {
            linked_browser::<usize>(None, k)
        };
        assert_eq!(got, k);
        if k % 2 == 0 {
            firsts += 1;
        } else {
            falls += 1;
        }
    }
    assert_eq!((firsts, falls), (500, 500));
}
