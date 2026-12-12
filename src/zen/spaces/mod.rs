// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub mod change_listeners;
pub mod collapsible_pins;
pub mod gradient_generator;
pub mod popup_listeners;
pub mod scrollbox;
pub mod space_icons;
pub mod tests;
pub mod workspace;
pub mod workspace_creation;
use workspace::Icon;

pub use change_listeners::{add_change_listeners, ChangeListener, ChangeListenerOptions};
pub use gradient_generator::{
    add_color_to_custom_list, add_custom_color, get_accent_color_for_ui, AddCustomColor,
    CustomColorListItem,
};
pub use popup_listeners::{add_popup_listeners, PopupListenerRegistration, PopupListeners};
pub use scrollbox::{active_scrollbox, ActiveWorkspaceElement, Scrollbox};
pub use space_icons::{active_index, WorkspaceButton};
pub use workspace::nsZenWorkspace;
pub use workspace_creation::{connected_move_callback, ElementMoveDisposition};

pub struct ZenSpaceManager {
    pub workspace_enabled: bool,
    pub active_workspace: Option<String>,
    pub workspace_icons: Vec<Icon>,
    pub _processing_resize: bool,
    pub _workspace_cache: Option<Vec<Workspace>>,
    pub _has_initialized_tabs_strip: bool,
}

pub struct Workspace {
    pub uuid: String,
    pub container_tab_id: usize,
}

impl ZenSpaceManager {
    pub fn new() -> Self {
        Self {
            workspace_enabled: true,
            active_workspace: None,
            workspace_icons: Vec::new(),
            _processing_resize: false,
            _workspace_cache: None,
            _has_initialized_tabs_strip: false,
        }
    }

    pub fn switch_tab_if_needed(&self, _tab: &str) {
        println!("Switching tab if needed...");
        // Mocking tab validity check
        let is_valid = true;
        if is_valid {
            println!("Setting gBrowser.selectedTab");
        } else {
            println!("Tab is no longer valid, cannot select it");
        }
    }

    pub fn get_default_container(&self) -> usize {
        if !self.workspace_enabled {
            return 0;
        }
        let workspaces = match &self._workspace_cache {
            Some(w) => w,
            None => return 0,
        };
        let active_workspace = match &self.active_workspace {
            Some(uuid) => uuid,
            None => return 0,
        };

        let workspace = workspaces.iter().find(|w| w.uuid == *active_workspace);
        match workspace {
            Some(w) => w.container_tab_id,
            None => 0,
        }
    }

    pub fn on_window_resize(&self, _event: Option<&str>) {
        if let Some(event) = _event {
            if event == "window" {
                println!("Window resize event received");
            }
        }
        println!("Updating tabs toolbar and checking workspace icons overflow...");

        // Mocking the parent element and its children
        let mut parent_icons = self.workspace_icons.clone();

        // Mocking gZenPinnedTabManager.expandedSidebarMode
        let expanded_sidebar_mode = false; // Mocked

        if !expanded_sidebar_mode {
            for icon in &mut parent_icons {
                if icon.tag_name == "toolbarbutton" {
                    icon.width = 0; // Reset to default size when in expanded mode
                }
            }
            println!("Removing icons-overflow attribute");
            return;
        }

        let max_button_size = 34; // `"macosx"=="macosx"` always true; mocked logic simplified. No `clippy::eq_op`.
        let min_button_size = max_button_size / 2;
        let separation = 3;

        // Calculate the total width needed for all icons
        let total_width: i32 = parent_icons
            .iter()
            .map(|_: &Icon| min_button_size + separation)
            .sum();

        // Check if the total width exceeds the parent's width.
        let parent_width = 1000; // Mocked from window.windowUtils.getBoundsWithoutFlushing

        if total_width > parent_width {
            println!("Setting icons-overflow to true");
        } else {
            println!("Removing icons-overflow attribute");
        }

        // Set the width of each icon to the maximum size they can fit on
        let width_per_button = ((parent_width - separation * (parent_icons.len() as i32 - 1))
            as f32
            / parent_icons.len() as f32)
            .max(min_button_size as f32) as i32;

        for icon in &mut parent_icons {
            if icon.tag_name == "toolbarbutton" {
                icon.width = std::cmp::min(width_per_button, max_button_size) as i32;
            }
        }
    }

    pub fn fix_tab_insert_location(&self, _tab: &str) {
        println!("Fixing tab insert location...");
        // Mocking tab attributes
        let has_essential = true;
        let is_pinned = false;

        if has_essential {
            println!("Inserting tab at end of essentials section");
        } else if is_pinned {
            println!("Inserting tab at end of pinned tabs container");
        }
    }

    pub fn update_overflowing_tabs(&self) {
        if !self._has_initialized_tabs_strip {
            return;
        }
        println!("Updating overflowing tabs status...");
        let current_workspace_strip_overflows = true; // Mocked

        if current_workspace_strip_overflows {
            println!("Setting overflow attribute on tab container");
        } else {
            println!("Removing overflow attribute from tab container");
        }
    }

    pub fn handle_tab_close_window(&self) {
        println!("Handling tab close window...");
        let close_window_with_empty = true; // Mocked
        if close_window_with_empty {
            println!("Executing cmd_closeWindow");
        }
    }
}

/// Clean-room `get activeWorkspace()`.
///
/// Original `ZenSpaceManager.mjs` `#activeWorkspace`; no `set activeWorkspace`, `getWorkspaces`, `Services.prefs`,
/// `privateWindowOrDisabled`, DOM. `None` absent; no unknown kind; no unsafe/FFI/command.
#[must_use]
pub fn active_workspace(manager: &ZenSpaceManager) -> Option<&str> {
    manager.active_workspace.as_deref()
}

/// Pure `document.getElementById` target for `activeWorkspaceElement`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkspaceElement {
    pub id: String,
    pub indicator: Option<WorkspaceIndicator>,
    pub tabs_container: Option<scrollbox::Scrollbox>,
}

/// Pure `activeWorkspaceElement.indicator`; no DOM.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkspaceIndicator {
    pub id: String,
}

impl WorkspaceIndicator {
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into() }
    }
}

impl WorkspaceElement {
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            indicator: None,
            tabs_container: None,
        }
    }

    #[must_use]
    pub fn with_tabs_container(
        id: impl Into<String>,
        tabs_container: scrollbox::Scrollbox,
    ) -> Self {
        Self {
            id: id.into(),
            indicator: None,
            tabs_container: Some(tabs_container),
        }
    }

    #[must_use]
    pub fn with_indicator(id: impl Into<String>, indicator: WorkspaceIndicator) -> Self {
        Self {
            id: id.into(),
            indicator: Some(indicator),
            tabs_container: None,
        }
    }
}

/// Clean-room `get activeWorkspaceElement()`.
///
/// Original `ZenSpaceManager.mjs` `workspaceElement(activeWorkspace)`, `document.getElementById(workspaceId)`;
/// `typeof workspaceId!=="string"` uses `workspaceId?.uuid`, already normalized to `activeWorkspace` string.
/// No DOM, no `#activeWorkspace` mutation, no unknown kind. `None` active workspace/no match.
#[must_use]
pub fn active_workspace_element<'a>(
    active_workspace: Option<&str>,
    workspace_elements: &'a [WorkspaceElement],
) -> Option<&'a WorkspaceElement> {
    let workspace_id = active_workspace?;
    workspace_elements
        .iter()
        .find(|element| element.id == workspace_id)
}

/// Clean-room `get activeWorkspaceIndicator()`.
///
/// Original `ZenSpaceManager.mjs` `activeWorkspaceElement?.indicator`; no DOM/`querySelector`/`setAttribute`/`removeAttribute`.
#[must_use]
pub fn active_workspace_indicator(
    active_workspace_element: Option<&WorkspaceElement>,
) -> Option<&WorkspaceIndicator> {
    active_workspace_element.and_then(|element| element.indicator.as_ref())
}

/// Clean-room `get activeWorkspaceStrip()`.
///
/// Original `ZenSpaceManager.mjs`: if `!_hasInitializedTabsStrip`, `gBrowser.tabContainer.arrowScrollbox`;
/// else `activeWorkspaceElement?.tabsContainer` (not `??`, `None` stays `None`). No DOM.
#[must_use]
pub fn active_workspace_strip<'a>(
    has_initialized_tabs_strip: bool,
    active_workspace_element: Option<&'a WorkspaceElement>,
    fallback_arrow_scrollbox: &'a scrollbox::Scrollbox,
) -> Option<&'a scrollbox::Scrollbox> {
    if !has_initialized_tabs_strip {
        Some(fallback_arrow_scrollbox)
    } else {
        active_workspace_element.and_then(|element| element.tabs_container.as_ref())
    }
}
