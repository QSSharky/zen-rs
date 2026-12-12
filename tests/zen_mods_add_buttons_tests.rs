// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::mods::{add_buttons, ActionButton, AddButtonsOutcome};

fn reference_add_buttons(
    action_button: Option<&ActionButton>,
    action_button_uninstall: Option<&ActionButton>,
    is_theme_installed: bool,
) -> Option<AddButtonsOutcome> {
    // Independent test reference for original `addButtons`, no DOM/events/async.
    action_button?;
    action_button_uninstall?;
    Some(AddButtonsOutcome {
        error_message_hidden: true,
        action_button_shown: !is_theme_installed,
        action_button_uninstall_shown: is_theme_installed,
        install_click_listener: true,
        uninstall_click_listener: true,
    })
}

fn buttons() -> (ActionButton, ActionButton) {
    (
        ActionButton::new("install-theme".to_string()),
        ActionButton::new("install-theme-uninstall".to_string()),
    )
}

#[test]
fn unit_returns_none_without_action_button_or_uninstall() {
    let (action, uninstall) = buttons();
    assert_eq!(add_buttons(None, Some(&uninstall), false), None);
    assert_eq!(add_buttons(Some(&action), None, false), None);
    assert_eq!(add_buttons(None, None, true), None);
}

#[test]
fn unit_not_installed_shows_install_and_requests_listeners() {
    let (action, uninstall) = buttons();
    let result = add_buttons(Some(&action), Some(&uninstall), false);
    assert_eq!(
        result,
        Some(AddButtonsOutcome {
            error_message_hidden: true,
            action_button_shown: true,
            action_button_uninstall_shown: false,
            install_click_listener: true,
            uninstall_click_listener: true
        })
    );
}

#[test]
fn unit_installed_shows_uninstall_and_requests_listeners() {
    let (action, uninstall) = buttons();
    let result = add_buttons(Some(&action), Some(&uninstall), true);
    assert_eq!(
        result,
        Some(AddButtonsOutcome {
            error_message_hidden: true,
            action_button_shown: false,
            action_button_uninstall_shown: true,
            install_click_listener: true,
            uninstall_click_listener: true
        })
    );
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let (action, uninstall) = buttons();
    for installed in [false, true] {
        assert_eq!(
            add_buttons(Some(&action), Some(&uninstall), installed),
            reference_add_buttons(Some(&action), Some(&uninstall), installed)
        );
    }
    assert_eq!(
        add_buttons(None, Some(&uninstall), false),
        reference_add_buttons(None, Some(&uninstall), false)
    );
}

#[test]
fn security_inert_payloads_no_unsafe_no_panic_no_unknown_kind() {
    // Inert `<script>`, `javascript:`, command-like ids are data; no DOM/events/FFI/command execution.
    let action = ActionButton::new("<script>alert(1)</script>".to_string());
    let uninstall = ActionButton::new("; rm -rf /".to_string());
    let result = add_buttons(Some(&action), Some(&uninstall), false);
    assert!(result.is_some());
    assert_eq!(add_buttons(None, Some(&uninstall), false), None);
}
