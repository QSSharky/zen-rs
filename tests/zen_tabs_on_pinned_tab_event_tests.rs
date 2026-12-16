// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// P4 RETRO tabs: per-branch tests for the clean-room
// `_onPinnedTabEvent` port (queue Q2996, original
// `ZenPinnedTabManager.mjs:143-165`). The port replaced the println
// mock that previously backed this DONE row (user decision
// 2026-12-16, spaces/welcome precedent). Baseline categories plus one
// test per guard/switch arm.

use rewritten_rust::zen::tabs::{on_pinned_tab_event, PinnedTabEventInput, PinnedTabEventResult};

fn base_input() -> PinnedTabEventInput {
    PinnedTabEventInput {
        enabled: true,
        action: "TabPinned".to_string(),
        tab_click_listener: false,
    }
}

fn inert() -> PinnedTabEventResult {
    PinnedTabEventResult::default()
}

#[test]
fn unit_tab_pinned_attaches_click_listener() {
    // The TabPinned arm: assign + add, nothing else.
    let result = on_pinned_tab_event(&base_input());
    assert!(result.click_listener_assigned);
    assert!(result.click_listener_added);
    assert!(!result.enabled_guard_returned);
    assert!(!result.click_listener_removed);
    assert!(!result.click_listener_deleted);
    assert!(!result.reset_pin_changed_url_called);
    assert!(!result.warned_unhandled_event);
}

#[test]
fn unit_tab_unpinned_without_listener_still_resets() {
    // The TabUnpinned guard false arm: no detach, but
    // resetPinChangedUrl runs (it sits outside the guard).
    let input = PinnedTabEventInput {
        action: "TabUnpinned".to_string(),
        tab_click_listener: false,
        ..base_input()
    };
    let result = on_pinned_tab_event(&input);
    assert!(!result.click_listener_removed);
    assert!(!result.click_listener_deleted);
    assert!(result.reset_pin_changed_url_called);
}

#[test]
fn unit_default_action_warns_and_does_nothing_else() {
    // The default arm: the warn flag only.
    let input = PinnedTabEventInput {
        action: "SomethingElse".to_string(),
        ..base_input()
    };
    let result = on_pinned_tab_event(&input);
    assert!(result.warned_unhandled_event);
    assert_eq!(
        result,
        PinnedTabEventResult {
            warned_unhandled_event: true,
            ..inert()
        }
    );
}

#[test]
fn contract_switch_arms_are_case_sensitive() {
    // JS `switch` uses strict equality: "tabpinned" and "TABUNPINNED"
    // fall to the default warn arm.
    for action in ["tabpinned", "TABUNPINNED", "Tab pinned", " TabPinned"] {
        let input = PinnedTabEventInput {
            action: action.to_string(),
            ..base_input()
        };
        let result = on_pinned_tab_event(&input);
        assert!(result.warned_unhandled_event, "{action} must warn");
        assert!(!result.click_listener_assigned);
        assert!(!result.reset_pin_changed_url_called);
    }
}

#[test]
fn contract_arms_are_mutually_exclusive() {
    // Exactly one side-effect group fires per call.
    for (action, listener) in [
        ("TabPinned", false),
        ("TabPinned", true),
        ("TabUnpinned", false),
        ("TabUnpinned", true),
        ("Other", false),
    ] {
        let input = PinnedTabEventInput {
            enabled: true,
            action: action.to_string(),
            tab_click_listener: listener,
        };
        let result = on_pinned_tab_event(&input);
        let groups = [
            result.enabled_guard_returned,
            result.click_listener_assigned,
            result.reset_pin_changed_url_called,
            result.warned_unhandled_event,
        ];
        assert_eq!(
            groups.iter().filter(|f| **f).count(),
            1,
            "exactly one group for ({action}, {listener})"
        );
        // The detach pair moves together.
        assert_eq!(result.click_listener_removed, result.click_listener_deleted);
        // The TabPinned pair moves together.
        assert_eq!(result.click_listener_assigned, result.click_listener_added);
    }
}

#[test]
fn edge_empty_action_warns_default() {
    // The empty string is just another default-arm action.
    let input = PinnedTabEventInput {
        action: String::new(),
        ..base_input()
    };
    assert!(on_pinned_tab_event(&input).warned_unhandled_event);
}

#[test]
fn behavioral_independent_reference_over_domain() {
    // Independent reference over the enabled x action x listener
    // domain, written in a different style; every field compared.
    fn reference(enabled: bool, action: &str, listener: bool) -> PinnedTabEventResult {
        if !enabled {
            return PinnedTabEventResult {
                enabled_guard_returned: true,
                ..inert()
            };
        }
        let mut outcome = inert();
        match action.chars().next() {
            Some('T') if action == "TabPinned" => {
                outcome.click_listener_assigned = true;
                outcome.click_listener_added = true;
            }
            Some('T') if action == "TabUnpinned" => {
                if listener {
                    outcome.click_listener_removed = true;
                    outcome.click_listener_deleted = true;
                }
                outcome.reset_pin_changed_url_called = true;
            }
            _ => {
                outcome.warned_unhandled_event = true;
            }
        }
        outcome
    }

    for enabled in [false, true] {
        for action in ["TabPinned", "TabUnpinned", "Weird", ""] {
            for listener in [false, true] {
                let input = PinnedTabEventInput {
                    enabled,
                    action: action.to_string(),
                    tab_click_listener: listener,
                };
                assert_eq!(
                    on_pinned_tab_event(&input),
                    reference(enabled, action, listener),
                    "mismatch for ({enabled}, {action:?}, {listener})"
                );
            }
        }
    }
}

#[test]
fn security_no_panic_over_action_matrix() {
    // Exotic action strings never panic; the arm flags stay coherent.
    for action in [
        "TabPinned",
        "TabUnpinned",
        "ünïcödé",
        "\u{7}",
        &"x".repeat(10_000),
        "null",
        "undefined",
    ] {
        let input = PinnedTabEventInput {
            action: action.to_string(),
            ..base_input()
        };
        let result = on_pinned_tab_event(&input);
        assert!(
            result.click_listener_assigned
                || result.enabled_guard_returned
                || result.reset_pin_changed_url_called
                || result.warned_unhandled_event
        );
    }
}

// Branch: the enabled guard — a disabled manager returns before the
// switch (even TabUnpinned does NOT reset).
#[test]
fn branch_disabled_guard_precedes_switch() {
    let input = PinnedTabEventInput {
        enabled: false,
        action: "TabUnpinned".to_string(),
        tab_click_listener: true,
    };
    let result = on_pinned_tab_event(&input);
    assert!(result.enabled_guard_returned);
    assert!(!result.click_listener_removed, "switch never ran");
    assert!(!result.reset_pin_changed_url_called);
    assert!(!result.warned_unhandled_event);
}

// Branch: the TabPinned arm — assign + add regardless of the previous
// listener state (the assignment overwrites).
#[test]
fn branch_tab_pinned_attaches_regardless_of_previous_state() {
    for listener in [false, true] {
        let input = PinnedTabEventInput {
            action: "TabPinned".to_string(),
            tab_click_listener: listener,
            ..base_input()
        };
        let result = on_pinned_tab_event(&input);
        assert!(result.click_listener_assigned);
        assert!(result.click_listener_added);
        assert!(!result.reset_pin_changed_url_called, "no reset on pin");
    }
}

// Branch: the TabUnpinned guard true arm — detach pair + reset.
#[test]
fn branch_tab_unpinned_with_listener_removes_and_deletes() {
    let input = PinnedTabEventInput {
        action: "TabUnpinned".to_string(),
        tab_click_listener: true,
        ..base_input()
    };
    let result = on_pinned_tab_event(&input);
    assert!(result.click_listener_removed);
    assert!(result.click_listener_deleted);
    assert!(result.reset_pin_changed_url_called);
    assert!(!result.click_listener_assigned);
}

// Branch: the TabUnpinned guard false arm — the detach pair is skipped
// but resetPinChangedUrl still runs (it is outside the if).
#[test]
fn branch_tab_unpinned_without_listener_skips_detach_only() {
    let input = PinnedTabEventInput {
        action: "TabUnpinned".to_string(),
        tab_click_listener: false,
        ..base_input()
    };
    let result = on_pinned_tab_event(&input);
    assert!(!result.click_listener_removed);
    assert!(!result.click_listener_deleted);
    assert!(
        result.reset_pin_changed_url_called,
        "reset runs without the listener guard"
    );
}

// Branch: the default arm — an unknown action warns and nothing else
// fires (uppercase near-miss included).
#[test]
fn branch_default_warns_and_no_side_effects() {
    let input = PinnedTabEventInput {
        action: "TABPINNED".to_string(),
        tab_click_listener: true,
        ..base_input()
    };
    let result = on_pinned_tab_event(&input);
    assert_eq!(
        result,
        PinnedTabEventResult {
            warned_unhandled_event: true,
            ..inert()
        }
    );
}
