// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::settings::{window_url, ZenSettings};

/// The verbatim settings window URL constant
/// (`ZenSettings.sys.mjs:11-12`, `SETTINGS_WINDOW_URL`).
const EXPECTED_URL: &str =
    "chrome://browser/content/zen-components/windows/zen-settings-window.xhtml";

#[test]
fn unit_returns_the_settings_window_url() {
    // Observed contract (`ZenSettings.sys.mjs:16-18`): the getter
    // returns the module constant `SETTINGS_WINDOW_URL` verbatim —
    // no concatenation, no formatting, no lookup.
    assert_eq!(window_url(), EXPECTED_URL);
}

#[test]
fn url_pinned_exactly() {
    // The pinned URL, witnessed three ways: full equality, the
    // chrome-scheme prefix and the xhtml suffix as independent
    // witnesses, and the exact 73-character length.
    assert_eq!(window_url(), EXPECTED_URL);
    assert!(window_url().starts_with("chrome://browser/content/"));
    assert!(window_url().ends_with("zen-settings-window.xhtml"));
    assert_eq!(window_url().len(), 73);
}

#[test]
fn edge_repeated_calls_static_identity() {
    // Edge: repeated calls yield the same `'static` value — the
    // constant's identity witness (equal content, distinct borrows
    // outlive any call scope).
    let first: &'static str = window_url();
    let second: &'static str = window_url();
    assert_eq!(first, second);
    assert!(std::ptr::eq(first, second));
}

#[test]
fn no_state_pure_constant() {
    // Distinct invocations cannot drift: the unit takes no arguments,
    // reads no state and mutates nothing — purity witnessed by
    // interleaved calls around an unrelated mutation of another
    // string.
    let mut unrelated = String::from("a");
    let before = window_url();
    unrelated.push_str("b");
    let after = window_url();
    assert_eq!(before, after);
    assert_eq!(before, EXPECTED_URL);
}

#[test]
fn behavioral_consumer_comparison_witness() {
    // Independent witness (distinct code path): the observed consumer
    // `src/zen/tests/settings/head.js:38` compares a window location
    // against `ZenSettings.windowURL` — the ported value compares
    // equal to the exact URL and unequal to anything else.
    let mock_location_href = EXPECTED_URL.to_string();
    assert!(mock_location_href == window_url());
    let other_href = String::from("chrome://browser/content/zen-components/other.xhtml");
    assert!(other_href != window_url());
}

#[test]
fn family_pin_struct_field_and_sibling_constants() {
    // Family pin: the initial-import mock struct field
    // `ZenSettings.window_url` (same carrier module) carries the
    // same literal — coexistence recorded, not unified; the sibling
    // `windowType` getter (Q2166, observed only, not ported) returns
    // the distinct `SETTINGS_WINDOW_TYPE` constant "Zen:Settings"
    // (12 chars vs the URL's 73).
    let settings = ZenSettings::new();
    assert_eq!(settings.window_url, window_url());
    assert_eq!(settings.window_type, "Zen:Settings");
    assert_eq!("Zen:Settings".len(), 12);
    assert_ne!("Zen:Settings", window_url());
}

#[test]
fn adversarial_lookalikes_never_equal_verbatim_constant() {
    // Security: adversarial lookalike values never compare equal to
    // the returned constant — traversal segments, NUL byte, slash
    // runs, unicode homoglyph-style variants, 10 000-char string —
    // the unit performs no interpretation and no I/O.
    let long = "x".repeat(10_000);
    let lookalikes: [&str; 7] = [
        "chrome://browser/content/zen-components/windows/../windows/zen-settings-window.xhtml",
        "chrome://browser/content/zen-components/windows/zen-settings-window.xhtml\0",
        "chrome:/browser/content/zen-components/windows/zen-settings-window.xhtml",
        "https://browser/content/zen-components/windows/zen-settings-window.xhtml",
        "",
        "хром://browser/content/zen-components/windows/zen-settings-window.xhtml",
        long.as_str(),
    ];
    for lookalike in lookalikes {
        assert_ne!(window_url(), lookalike);
    }
    assert_eq!(window_url(), EXPECTED_URL);
}
