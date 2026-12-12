// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Popup `addEventListener` registry entry; `handler` inert data, never invoked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PopupListenerRegistration {
    pub target: String,
    pub event_type: String,
    pub handler: String,
    /// Original `popuphidden` handler clears context-menu data after nested `setTimeout`; recorded as flag only.
    pub deferred_clear: bool,
}

/// `addPopupListeners()` registration plan; no events are dispatched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PopupListeners {
    pub workspace_actions_registrations: Vec<PopupListenerRegistration>,
    pub container_tab_menu_registrations: Vec<PopupListenerRegistration>,
}

/// Clean-room `addPopupListeners()`.
///
/// Original `src/zen/spaces/ZenSpaceManager.mjs:1322-1347`: `document.getElementById("zenWorkspaceMoreActions")`
/// gets `popupshowing` -> `updateWorkspaceActionsMenu` and `popuphidden` -> nested `setTimeout` clearing
/// `#contextMenuData`; `document.getElementById("context_zenWorkspacesOpenInContainerTab")` gets
/// `popupshowing` -> `updateWorkspaceActionsMenuContainer` and `command` -> `contextChangeContainerTab`.
/// Called once at startup (line 174). Pure registration plan; no DOM `document`/`getElementById`,
/// no `addEventListener`, no event dispatch, no callback invocation, no `setTimeout`,
/// no `#contextMenuData` mutation, no unknown kind. `add_mouse_actions`, `add_event_listener`,
/// `add_listener` separate units.
#[must_use]
pub fn add_popup_listeners(
    workspace_actions_target: &str,
    container_tab_menu_target: &str,
) -> PopupListeners {
    let workspace_actions_registrations = vec![
        registration(
            workspace_actions_target,
            "popupshowing",
            "updateWorkspaceActionsMenu",
            false,
        ),
        registration(
            workspace_actions_target,
            "popuphidden",
            "clearContextMenuDataDeferred",
            true,
        ),
    ];
    let container_tab_menu_registrations = vec![
        registration(
            container_tab_menu_target,
            "popupshowing",
            "updateWorkspaceActionsMenuContainer",
            false,
        ),
        registration(
            container_tab_menu_target,
            "command",
            "contextChangeContainerTab",
            false,
        ),
    ];
    PopupListeners {
        workspace_actions_registrations,
        container_tab_menu_registrations,
    }
}

fn registration(
    target: &str,
    event_type: &str,
    handler: &str,
    deferred_clear: bool,
) -> PopupListenerRegistration {
    PopupListenerRegistration {
        target: target.to_string(),
        event_type: event_type.to_string(),
        handler: handler.to_string(),
        deferred_clear,
    }
}
