// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// P4 RETRO citation backfill (2026-12-16): backs queue Q2695
// addPopupListeners — original ZenSpaceManager.mjs:1322-1347.
// Straight-line in original AND port (0 branches): the 6 existing
// tests cover all behaviour; branch tests were intentionally
// skipped as duplicates (spaces RETRO session decision, FINDINGS
// «P4 RETRO spaces»). This comment adds the R4 citation edge.
#![forbid(unsafe_code)]

use rewritten_rust::zen::spaces::{add_popup_listeners, PopupListenerRegistration, PopupListeners};

fn reference_add_popup_listeners(
    workspace_actions_target: &str,
    container_tab_menu_target: &str,
) -> PopupListeners {
    // Independent test reference for original registration list, no DOM/timers/dispatch.
    let workspace_actions_registrations = vec![
        PopupListenerRegistration {
            target: workspace_actions_target.into(),
            event_type: "popupshowing".into(),
            handler: "updateWorkspaceActionsMenu".into(),
            deferred_clear: false,
        },
        PopupListenerRegistration {
            target: workspace_actions_target.into(),
            event_type: "popuphidden".into(),
            handler: "clearContextMenuDataDeferred".into(),
            deferred_clear: true,
        },
    ];
    let container_tab_menu_registrations = vec![
        PopupListenerRegistration {
            target: container_tab_menu_target.into(),
            event_type: "popupshowing".into(),
            handler: "updateWorkspaceActionsMenuContainer".into(),
            deferred_clear: false,
        },
        PopupListenerRegistration {
            target: container_tab_menu_target.into(),
            event_type: "command".into(),
            handler: "contextChangeContainerTab".into(),
            deferred_clear: false,
        },
    ];
    PopupListeners {
        workspace_actions_registrations,
        container_tab_menu_registrations,
    }
}

#[test]
fn unit_workspace_actions_popupshowing_and_popuphidden() {
    let listeners = add_popup_listeners("zenWorkspaceMoreActions", "other");
    assert_eq!(listeners.workspace_actions_registrations.len(), 2);
    assert_eq!(
        listeners.workspace_actions_registrations[0].event_type,
        "popupshowing"
    );
    assert_eq!(
        listeners.workspace_actions_registrations[0].handler,
        "updateWorkspaceActionsMenu"
    );
    assert!(!listeners.workspace_actions_registrations[0].deferred_clear);
    assert_eq!(
        listeners.workspace_actions_registrations[1].event_type,
        "popuphidden"
    );
    assert!(listeners.workspace_actions_registrations[1].deferred_clear);
}

#[test]
fn unit_container_tab_menu_popupshowing_and_command() {
    let listeners = add_popup_listeners("other", "context_zenWorkspacesOpenInContainerTab");
    assert_eq!(listeners.container_tab_menu_registrations.len(), 2);
    let types: Vec<_> = listeners
        .container_tab_menu_registrations
        .iter()
        .map(|r| r.event_type.as_str())
        .collect();
    assert_eq!(types, ["popupshowing", "command"]);
    assert!(listeners
        .container_tab_menu_registrations
        .iter()
        .all(|r| !r.deferred_clear));
}

#[test]
fn edge_targets_kept_separate_no_crosstalk() {
    let listeners = add_popup_listeners("a-target", "b-target");
    assert!(listeners
        .workspace_actions_registrations
        .iter()
        .all(|r| r.target == "a-target"));
    assert!(listeners
        .container_tab_menu_registrations
        .iter()
        .all(|r| r.target == "b-target"));
}

#[test]
fn edge_empty_targets_no_bounds_no_panic() {
    let listeners = add_popup_listeners("", "");
    assert_eq!(listeners.workspace_actions_registrations.len(), 2);
    assert_eq!(listeners.container_tab_menu_registrations.len(), 2);
    assert!(listeners
        .workspace_actions_registrations
        .iter()
        .chain(listeners.container_tab_menu_registrations.iter())
        .all(|r| r.target.is_empty()));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    assert_eq!(
        add_popup_listeners(
            "zenWorkspaceMoreActions",
            "context_zenWorkspacesOpenInContainerTab"
        ),
        reference_add_popup_listeners(
            "zenWorkspaceMoreActions",
            "context_zenWorkspacesOpenInContainerTab"
        )
    );
}

#[test]
fn security_inert_payloads_stored_verbatim_no_execution() {
    // Inert `<script>`, `javascript:`, command-like targets are data; no DOM/timers/FFI/command execution.
    let listeners = add_popup_listeners("javascript:alert(1)", "<script>alert(1)</script>");
    assert_eq!(
        listeners.workspace_actions_registrations[0].target,
        "javascript:alert(1)"
    );
    assert_eq!(
        listeners.container_tab_menu_registrations[0].target,
        "<script>alert(1)</script>"
    );
    let other = add_popup_listeners("; rm -rf /", "<script>");
    assert_eq!(
        other.workspace_actions_registrations[1].target,
        "; rm -rf /"
    );
    assert_eq!(other.container_tab_menu_registrations[1].target, "<script>");
}
