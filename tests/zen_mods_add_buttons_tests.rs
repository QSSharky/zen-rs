// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// P4 RETRO mods (kbs/Q1319 + compact-mode Q0963 precedent — host
// VERIFIED faithful in `src/zen/mods/marketplace_child.rs:57`,
// NOT touched; tests completed to per-branch baseline): backs
// queue Q2049 addButtons — original
// `ZenModsMarketplaceChild.sys.mjs:106-133`, size 28. The host
// models the core: the two-presence guard (`!actionButton ||
// !actionButtonUninstall` → early return) BEFORE the body; the
// unconditional `errorMessage.classList.add("hidden")` after it;
// the theme branch (`isThemeInstalled(themeId)` awaited —
// installed → uninstall button shown, else the action button
// shown); BOTH click listeners registered unconditionally. Seam
// notes (recorded, host faithful): the `install-theme-error`
// element is assumed present (a null would throw in JS — the host
// records the effect); `zen-theme-id` + the async
// `isThemeInstalled` resolve to the `is_theme_installed: bool`
// input. The 5 original tests below stay byte-identical; the
// additions pin the per-branch arms (size 28 > 20 → per-branch
// rule), the edge category (ids are never read by this function)
// and the extended behavioral domain.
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

// P4 RETRO additions below (the 5 tests above stay byte-identical).

// Branch: the guard's first arm — the action button is MISSING
// (`!actionButton`): early return, NOTHING runs (not even the error
// hide — the guard precedes it). Both theme states stay dark.
#[test]
fn branch_guard_action_button_missing() {
    let (_action, uninstall) = buttons();
    assert_eq!(add_buttons(None, Some(&uninstall), false), None);
    assert_eq!(add_buttons(None, Some(&uninstall), true), None);
}

// Branch: the guard's second arm — the uninstall button is MISSING
// (`!actionButtonUninstall`): early return, same darkness.
#[test]
fn branch_guard_uninstall_button_missing() {
    let (action, _uninstall) = buttons();
    assert_eq!(add_buttons(Some(&action), None, false), None);
    assert_eq!(add_buttons(Some(&action), None, true), None);
}

// Branch: the guard's third arm — BOTH missing: early return (the
// `||` short-circuits, but the outcome is identical either way).
#[test]
fn branch_guard_both_missing() {
    assert_eq!(add_buttons(None, None, false), None);
    assert_eq!(add_buttons(None, None, true), None);
}

// Branch: the theme arm INSTALLED — the uninstall button shows,
// the action button stays hidden (the `if` side); the error hide
// and BOTH listeners still ran.
#[test]
fn branch_theme_installed_shows_uninstall() {
    let (action, uninstall) = buttons();
    let result = add_buttons(Some(&action), Some(&uninstall), true).unwrap();
    assert!(result.action_button_uninstall_shown);
    assert!(!result.action_button_shown);
    assert!(result.error_message_hidden);
    assert!(result.install_click_listener);
    assert!(result.uninstall_click_listener);
}

// Branch: the theme arm NOT installed — the action button shows
// (the `else` side); the exact complement of the installed arm.
#[test]
fn branch_theme_not_installed_shows_action() {
    let (action, uninstall) = buttons();
    let result = add_buttons(Some(&action), Some(&uninstall), false).unwrap();
    assert!(result.action_button_shown);
    assert!(!result.action_button_uninstall_shown);
    assert!(result.error_message_hidden);
    assert!(result.install_click_listener);
    assert!(result.uninstall_click_listener);
}

// Edge: `add_buttons` NEVER reads the button ids — the JS guard
// checks element presence only (the `this.actionButton` getters
// find by id upstream). Empty, unicode and huge ids change
// nothing.
#[test]
fn edge_ids_are_unused_by_this_function() {
    let empty = ActionButton::new("".to_string());
    let weird = ActionButton::new("zen-theme-\u{1F600}-id".to_string());
    let huge = ActionButton::new("x".repeat(100_000));
    let (_action, uninstall) = buttons();
    let base = add_buttons(Some(&weird), Some(&uninstall), true);
    assert_eq!(add_buttons(Some(&empty), Some(&uninstall), true), base);
    assert_eq!(add_buttons(Some(&huge), Some(&uninstall), true), base);
    assert!(base.is_some());
}

// Behavioral: the extended domain — the guard's three miss-arms
// (x both theme states) plus both happy arms, against the
// existing independent reference.
#[test]
fn behavioral_reference_over_extended_domain() {
    let (action, uninstall) = buttons();
    let domain: Vec<(Option<&ActionButton>, Option<&ActionButton>, bool, &str)> = vec![
        (None, None, false, "both-missing"),
        (None, None, true, "both-missing-installed"),
        (None, Some(&uninstall), false, "action-missing"),
        (None, Some(&uninstall), true, "action-missing-installed"),
        (Some(&action), None, false, "uninstall-missing"),
        (Some(&action), None, true, "uninstall-missing-installed"),
        (Some(&action), Some(&uninstall), false, "fresh-theme"),
        (Some(&action), Some(&uninstall), true, "installed-theme"),
    ];
    for (a, u, installed, name) in domain {
        assert_eq!(
            add_buttons(a, u, installed),
            reference_add_buttons(a, u, installed),
            "case: {name}"
        );
    }
}
