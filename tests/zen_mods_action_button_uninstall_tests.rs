// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::mods::{
    action_button_uninstall, ActionButton, ACTION_BUTTON_UNINSTALL_ID,
};

fn reference_action_button_uninstall(elements: &[ActionButton]) -> Option<&ActionButton> {
    // Independent test reference: first element whose `id` is exactly `install-theme-uninstall`.
    elements
        .iter()
        .find(|element| element.id.as_str() == "install-theme-uninstall")
}

#[test]
fn unit_finds_install_theme_uninstall() {
    let elements = vec![
        ActionButton::new("install-theme"),
        ActionButton::new("install-theme-uninstall"),
    ];
    assert_eq!(
        action_button_uninstall(&elements).map(|element| element.id.as_str()),
        Some("install-theme-uninstall")
    );
    assert_eq!(ACTION_BUTTON_UNINSTALL_ID, "install-theme-uninstall");
}

#[test]
fn unit_none_when_absent_or_empty() {
    assert_eq!(action_button_uninstall(&[]), None);
    assert_eq!(
        action_button_uninstall(&[ActionButton::new("install-theme")]),
        None
    );
    assert_eq!(
        action_button_uninstall(&[ActionButton::new("install-theme-uninstall-x")]),
        None
    );
}

#[test]
fn edge_exact_id_case_no_trim_no_dom_no_bounds() {
    let elements = vec![
        ActionButton::new(" install-theme-uninstall"),
        ActionButton::new("install-theme-uninstall "),
        ActionButton::new("INSTALL-THEME-UNINSTALL"),
        ActionButton::new("install-theme-uninstall"),
    ];
    assert_eq!(
        action_button_uninstall(&elements).map(|element| element.id.as_str()),
        Some("install-theme-uninstall")
    );
    assert_eq!(action_button_uninstall(&elements[..0]), None);
    assert_eq!(
        action_button_uninstall(&elements[1..]).map(|element| element.id.as_str()),
        Some("install-theme-uninstall")
    );
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let elements = vec![
        ActionButton::new(""),
        ActionButton::new("install-theme"),
        ActionButton::new("other"),
        ActionButton::new("install-theme-uninstall"),
        ActionButton::new("install-theme-uninstall"),
    ];
    assert_eq!(
        action_button_uninstall(&elements),
        reference_action_button_uninstall(&elements)
    );
    assert_eq!(
        action_button_uninstall(&[]),
        reference_action_button_uninstall(&[])
    );
    assert_eq!(
        action_button_uninstall(&elements[..3]),
        reference_action_button_uninstall(&elements[..3])
    );
}

#[test]
fn security_inert_payloads_no_unsafe_no_unknown_kind() {
    // Inert `<script>`, `javascript:`, command-like strings are ids only; never executed or passed to DOM.
    let elements = vec![
        ActionButton::new("<script>alert(1)</script>"),
        ActionButton::new("javascript:alert(1)"),
        ActionButton::new("; rm -rf /"),
        ActionButton::new("install-theme-uninstall"),
    ];
    assert_eq!(
        action_button_uninstall(&elements).map(|element| element.id.as_str()),
        Some("install-theme-uninstall")
    );
    assert_eq!(action_button_uninstall(&elements[..3]), None);
}
