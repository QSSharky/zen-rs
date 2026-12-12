// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub struct Browser {
    pub num_zen_essentials: usize,
    pub selected_tab: Option<usize>,
    pub selected_tabs: Vec<usize>,
    pub visible_tabs: Vec<usize>,
}

pub struct ZenWorkspaces {
    pub active_workspace: Option<String>,
    pub container_specific_essentials: bool,
    pub active_workspace_element: Option<String>,
}

pub struct GlobalContext {
    pub browser: Browser,
    pub workspaces: ZenWorkspaces,
}

impl Browser {
    pub fn is_tab(&self, tab_id: usize) -> bool {
        true
    }
    pub fn is_tab_group(&self, tab_id: usize) -> bool {
        false
    }
}

impl ZenWorkspaces {
    pub fn get_active_workspace_from_cache(&self) -> Option<String> {
        self.active_workspace.clone()
    }
}
