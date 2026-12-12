// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::mods::{action_button, ActionButton, ACTION_BUTTON_ID};

fn reference_action_button(elements: &[ActionButton]) -> Option<&ActionButton> {
    // Independent test reference: first element whose `id` is exactly `install-theme`.
    elements
        .iter()
        .find(|element| element.id.as_str() == "install-theme")
}

#[test]
fn unit_finds_install_theme() {
    let elements = vec![
        ActionButton::new("other"),
        ActionButton::new("install-theme"),
    ];
    let found = action_button(&elements);
    assert_eq!(
        found.map(|element| element.id.as_str()),
        Some("install-theme")
    );
    assert_eq!(ACTION_BUTTON_ID, "install-theme");
}

#[test]
fn unit_none_when_absent_or_empty() {
    assert_eq!(action_button(&[]), None);
    assert_eq!(
        action_button(&[ActionButton::new("install-theme-uninstall")]),
        None
    );
    assert_eq!(action_button(&[ActionButton::new("install-theme-x")]), None);
}

#[test]
fn edge_exact_id_case_no_trim_no_dom_no_bounds() {
    let elements = vec![
        ActionButton::new(" install-theme"),
        ActionButton::new("install-theme "),
        ActionButton::new("INSTALL-THEME"),
        ActionButton::new("install-theme"),
    ];
    assert_eq!(
        action_button(&elements).map(|element| element.id.as_str()),
        Some("install-theme")
    );
    assert_eq!(action_button(&elements[..0]), None);
    assert_eq!(
        action_button(&elements[1..]).map(|element| element.id.as_str()),
        Some("install-theme")
    );
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let elements = vec![
        ActionButton::new(""),
        ActionButton::new("install-theme-uninstall"),
        ActionButton::new("other"),
        ActionButton::new("install-theme"),
        ActionButton::new("install-theme"),
    ];
    assert_eq!(action_button(&elements), reference_action_button(&elements));
    assert_eq!(action_button(&[]), reference_action_button(&[]));
    assert_eq!(
        action_button(&elements[..3]),
        reference_action_button(&elements[..3])
    );
}

#[test]
fn security_inert_payloads_no_unsafe_no_unknown_kind() {
    // Inert `<script>`, `javascript:`, command-like strings are ids only; never executed or passed to DOM.
    let elements = vec![
        ActionButton::new("<script>alert(1)</script>"),
        ActionButton::new("javascript:alert(1)"),
        ActionButton::new("; rm -rf /"),
        ActionButton::new("install-theme"),
    ];
    assert_eq!(
        action_button(&elements).map(|element| element.id.as_str()),
        Some("install-theme")
    );
    assert_eq!(action_button(&elements[..3]), None);
}
