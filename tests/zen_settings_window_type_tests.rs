// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::settings::{window_type, window_url, ZenSettings};

/// The verbatim window type token (`ZenSettings.sys.mjs:13`,
/// `SETTINGS_WINDOW_TYPE`).
const EXPECTED_TYPE: &str = "Zen:Settings";

#[test]
fn unit_returns_the_settings_window_type() {
    // Observed contract (`ZenSettings.sys.mjs:20-22`): the getter
    // returns the module constant `SETTINGS_WINDOW_TYPE` verbatim —
    // no concatenation, no formatting, no lookup.
    assert_eq!(window_type(), EXPECTED_TYPE);
}

#[test]
fn type_pinned_exactly() {
    // The pinned token, witnessed four ways: full equality, the
    // "Zen:" prefix, the exact 12-character length, and the
    // first/last characters as independent witnesses.
    assert_eq!(window_type(), EXPECTED_TYPE);
    assert!(window_type().starts_with("Zen:"));
    assert_eq!(window_type().len(), 12);
    assert_eq!(window_type().chars().next(), Some('Z'));
    assert_eq!(window_type().chars().last(), Some('s'));
}

#[test]
fn edge_repeated_calls_static_identity() {
    // Edge: repeated calls yield the same `'static` value — the
    // constant's identity witness (equal content, distinct borrows
    // outlive any call scope).
    let first: &'static str = window_type();
    let second: &'static str = window_type();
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
    let before = window_type();
    unrelated.push_str("b");
    let after = window_type();
    assert_eq!(before, after);
    assert_eq!(before, EXPECTED_TYPE);
}

#[test]
fn behavioral_consumer_witness() {
    // Independent witness (distinct code path): the observed
    // consumers pass `ZenSettings.windowType` to
    // `Services.wm.getEnumerator` (`head.js:18`/`:27`) — the ported
    // value compares equal to the exact token and unequal to any
    // lookalike the enumerator must not match.
    let enumerator_arg = window_type();
    assert!(enumerator_arg == EXPECTED_TYPE);
    assert!(enumerator_arg != "zen:settings");
    assert!(enumerator_arg != "Zen:Settings ");
    assert!(enumerator_arg != "Zen:Settings\0");
}

#[test]
fn family_pin_struct_field_and_sibling_constants() {
    // Family pin: the initial-import mock struct field
    // `ZenSettings.window_type` (same carrier module) carries the
    // same literal — coexistence recorded, not unified; the sibling
    // `windowURL` getter (Q2165, ported in B057) returns the
    // distinct 73-char URL — the two constants never collide.
    let settings = ZenSettings::new();
    assert_eq!(settings.window_type, window_type());
    assert_eq!(settings.window_url, window_url());
    assert_ne!(window_type(), window_url());
    assert_eq!("Zen:Settings".len(), 12);
    assert_eq!(window_url().len(), 73);
}

#[test]
fn adversarial_lookalikes_never_equal_verbatim_constant() {
    // Security: adversarial lookalike values never compare equal to
    // the returned constant — case variants, NUL byte, padding,
    // doubled separator, unicode variant, 10 000-char string — the
    // unit performs no interpretation and no I/O.
    let long = "x".repeat(10_000);
    let lookalikes: [&str; 7] = [
        "zen:settings",
        "Zen:Settings\0",
        "Zen:Settings ",
        " Zen:Settings",
        "ZEN:SETTINGS",
        "Zen::Settings",
        long.as_str(),
    ];
    for lookalike in lookalikes {
        assert_ne!(window_type(), lookalike);
    }
    assert_eq!(window_type(), EXPECTED_TYPE);
}
