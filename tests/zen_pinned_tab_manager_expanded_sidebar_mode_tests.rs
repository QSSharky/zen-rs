// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get expandedSidebarMode()` —
// `src/zen/tabs/ZenPinnedTabManager.mjs:1042` (Q3029 — size 5):
// the documentElement.getAttribute("zen-sidebar-expanded") === "true"
// strict comparison. Citation: ZenPinnedTabManager.mjs:1042 — the
// queue row Q3029 (own line, exact, no range). Pins from probe
// b198_probe.js P6 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::tabs::expanded_sidebar_mode;
use std::cell::Cell;

/// The IN-TEST reference — an independent strict-comparison model.
fn ref_expanded(attr_value: Option<&str>) -> bool {
    // JS: getAttribute("zen-sidebar-expanded") === "true"
    attr_value == Some("true")
}

#[test]
fn unit_exact_true_string_only() {
    // P6: ONLY the exact string "true" yields true — the strict ===
    // (case-sensitive, no trimming).
    assert!(expanded_sidebar_mode(|_| Some("true".to_string())));
    assert!(!expanded_sidebar_mode(|_| Some("TRUE".to_string())));
    assert!(!expanded_sidebar_mode(|_| Some("True".to_string())));
    assert!(!expanded_sidebar_mode(|_| Some("true ".to_string())));
    assert!(!expanded_sidebar_mode(|_| Some(" true".to_string())));
}

#[test]
fn unit_false_and_other_strings() {
    // P6: "false" and any other string → false.
    for v in ["false", "yes", "1", "", "expanded", "TRUE"] {
        assert!(!expanded_sidebar_mode(|_| Some(v.to_string())), "v={v:?}");
    }
}

#[test]
fn unit_absent_attribute_none() {
    // P6: the absent attribute (getAttribute → null) → None → false
    // (null === "true" is false in JS).
    assert!(!expanded_sidebar_mode(|_| None));
}

#[test]
fn unit_attribute_name_literal_verbatim() {
    // The VERBATIM attribute name reaches the seam:
    // "zen-sidebar-expanded" (ZenPinnedTabManager.mjs:1044).
    let seen = std::cell::RefCell::new(String::new());
    expanded_sidebar_mode(|name| {
        *seen.borrow_mut() = name.to_string();
        None
    });
    assert_eq!(*seen.borrow(), "zen-sidebar-expanded");
}

#[test]
fn unit_seam_called_exactly_once() {
    // One call in — one attribute read out (no caching inside the
    // port; every getter call re-reads).
    let calls = Cell::new(0);
    for _ in 0..3 {
        expanded_sidebar_mode(|_| {
            calls.set(calls.get() + 1);
            Some("true".to_string())
        });
    }
    assert_eq!(calls.get(), 3);
}

#[test]
fn unit_security_extreme_strings_no_panic() {
    // Security pin: long/unicode attribute values never panic (the
    // comparison is a plain string equality).
    let long = "t".repeat(10000);
    assert!(!expanded_sidebar_mode(|_| Some(long.clone())));
    assert!(!expanded_sidebar_mode(|_| Some("тест".to_string())));
    assert!(expanded_sidebar_mode(|_| Some("true".to_string())));
}

#[test]
fn family_pair_mock_shape_distinct() {
    // Family pin: the spaces/mocks.rs ZenPinnedTabManager mock's
    // `expanded_sidebar_mode` impl method (a constant `false` mock)
    // is a DIFFERENT item (impl method — not a module-level fn; the
    // audit does not count impl methods); this port is the real
    // getter logic. Witnessed by the real port transforming the
    // attribute value (the mock never would).
    assert!(expanded_sidebar_mode(|_| Some("true".to_string())));
    assert!(!expanded_sidebar_mode(|_| Some("false".to_string())));
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every attribute-value shape matches the
    // independent reference — stable answers, no drift.
    let shapes: [Option<&str>; 6] = [
        Some("true"),
        Some("false"),
        None,
        Some("TRUE"),
        Some("true "),
        Some("1"),
    ];
    for i in 0..1000 {
        let shape = shapes[i % shapes.len()];
        let actual = expanded_sidebar_mode(|_| shape.map(String::from));
        assert_eq!(actual, ref_expanded(shape), "case {i}");
    }
}
