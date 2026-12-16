// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#[cfg(test)]
mod tests {
    use crate::zen::spaces::workspace::nsZenWorkspace;
    use crate::zen::spaces::{Workspace, ZenSpaceManager};
    use std::sync::Arc;

    #[test]
    fn test_workspace_manager_initialization() {
        let manager = ZenSpaceManager::new();
        assert!(manager.workspace_enabled);
        assert!(manager.active_workspace.is_none());
    }

    #[test]
    fn test_workspace_manager_get_default_container() {
        let manager = ZenSpaceManager::new();
        assert_eq!(manager.get_default_container(), 0);
    }

    #[test]
    fn test_ns_zen_workspace_new() {
        let ws = nsZenWorkspace::new();
        assert_eq!(ws.markup, "");
        assert!(ws.applied_palette.is_none());
    }

    #[test]
    fn test_ns_zen_workspace_fix_tab_insert_location() {
        let ws = nsZenWorkspace::new();
        ws.fix_tab_insert_location("test_tab");
    }

    #[test]
    fn test_ns_zen_workspace_update_overflowing_tabs() {
        let ws = nsZenWorkspace::new();
        ws.update_overflowing_tabs();
    }

    #[test]
    fn test_ns_zen_workspace_handle_tab_close_window() {
        let ws = nsZenWorkspace::new();
        ws.handle_tab_close_window();
    }

    #[test]
    fn test_ns_zen_workspace_get_essentials_section() {
        let ws = nsZenWorkspace::new();
        assert_eq!(ws.get_essentials_section(0), Some(100));
    }

    #[test]
    fn test_ns_zen_workspace_pinned_tabs_container() {
        let ws = nsZenWorkspace::new();
        assert_eq!(ws.pinned_tabs_container(), Some(200));
    }
}
