/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

// Changed: clean-room rewrite in Rust; no original code copied.
// Changed: added `current_view` field and `remove_group` (clean-room; no original code copied).

pub mod nodes;
use nodes::{nsSplitLeafNode, nsSplitNode, Node, PositionToRoot, ZenViewSplitterNodes};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplitData {
    pub tabs: Vec<String>,
    pub grid_type: String,
    pub layout_tree: Option<usize>,
}

pub struct ZenViewSplitter {
    pub nodes: ZenViewSplitterNodes,
    pub can_split: bool,
    pub selected_tab: Option<String>,
    pub empty_tab: Option<String>,
    pub data: Vec<SplitData>,
    /// Index of the currently active split group, or `-1` when none is active.
    /// Clean-room mirror of original `currentView` (initialized to `-1`).
    pub current_view: i64,
    pub max_tabs: usize,
    pub split_view_tabs: std::collections::HashSet<String>,
}

impl ZenViewSplitter {
    pub fn new() -> Self {
        Self {
            nodes: ZenViewSplitterNodes::new(),
            can_split: true,
            selected_tab: None,
            empty_tab: None,
            data: Vec::new(),
            current_view: -1,
            max_tabs: 4,
            split_view_tabs: std::collections::HashSet::new(),
        }
    }

    pub fn create_empty_split(&mut self, side: &str) {
        if !self.can_split {
            return;
        }
        let selected_tab = self.selected_tab.clone().unwrap_or_default();
        let empty_tab = self.empty_tab.clone().unwrap_or_default();
        let grid_type = if side == "top" || side == "bottom" {
            "hsep"
        } else {
            "vsep"
        };
        let top_or_left = side == "top" || side == "left";
        let tabs = if top_or_left {
            vec![empty_tab.clone(), selected_tab.clone()]
        } else {
            vec![selected_tab.clone(), empty_tab.clone()]
        };
        let layout_tree = self.calculate_layout_tree(tabs.clone(), grid_type);
        let data = SplitData {
            tabs,
            grid_type: grid_type.to_string(),
            layout_tree,
        };
        self.data.push(data);
        // activateSplitView, gBrowser.selectedTab = emptyTab, setTimeout(...)
        // are UI/DOM side effects not implemented in clean-room core.
    }

    pub fn calculate_layout_tree(&mut self, tabs: Vec<String>, grid_type: &str) -> Option<usize> {
        if grid_type == "vsep" || (tabs.len() == 2 && grid_type == "grid") {
            let root_node_idx = self.nodes.add_split("row", 100.0);
            let mut children = Vec::new();
            let size = if tabs.is_empty() {
                0.0
            } else {
                100.0 / tabs.len() as f32
            };
            for tab in &tabs {
                children.push(self.nodes.add_leaf(tab.clone(), size));
            }
            self.nodes.set_children(root_node_idx, children);
            Some(root_node_idx)
        } else if grid_type == "hsep" {
            let root_node_idx = self.nodes.add_split("column", 100.0);
            let mut children = Vec::new();
            let size = if tabs.is_empty() {
                0.0
            } else {
                100.0 / tabs.len() as f32
            };
            for tab in &tabs {
                children.push(self.nodes.add_leaf(tab.clone(), size));
            }
            self.nodes.set_children(root_node_idx, children);
            Some(root_node_idx)
        } else if grid_type == "grid" {
            let root_node_idx = self.nodes.add_split("row", 100.0);
            let row_width = 100.0 / ((tabs.len() as f32 / 2.0).ceil().max(1.0));

            let mut i = 0;
            while i + 1 < tabs.len() {
                let column_node_idx = self.nodes.add_split("column", row_width);
                let c1 = self.nodes.add_leaf(tabs[i].clone(), 50.0);
                let c2 = self.nodes.add_leaf(tabs[i + 1].clone(), 50.0);
                self.nodes.set_children(column_node_idx, vec![c1, c2]);
                self.nodes.add_child(root_node_idx, column_node_idx, false);
                i += 2;
            }

            if tabs.len() % 2 != 0 && !tabs.is_empty() {
                let last_tab_idx = self.nodes.add_leaf(tabs[tabs.len() - 1].clone(), row_width);
                self.nodes.add_child(root_node_idx, last_tab_idx, false);
            }
            Some(root_node_idx)
        } else {
            // Original JS returns undefined (None) for unknown grid types
            None
        }
    }

    /// Clean-room rewrite of `removeGroup(groupIndex)`.
    ///
    /// Evidence (reading only; original NOT executed), original
    /// `src/zen/split-view/ZenViewSplitter.mjs`, `removeGroup`, lines 1158-1175:
    /// - `this._data.splice(groupIndex, 1);` (line 1174): remove `data[group_index]`;
    /// - `if (this.currentView === groupIndex) { this.deactivateCurrentSplitView(); }`
    ///   (lines 1166-1167): `deactivateCurrentSplitView()` sets `currentView = -1`
    ///   (line 1616); here `current_view = -1`;
    /// - `else if (this.currentView > groupIndex) { this.currentView--; }`
    ///   (lines 1168-1170): `current_view -= 1`;
    /// - otherwise `current_view` is unchanged.
    ///
    /// Skipped original side effects (not part of this clean-room core):
    /// `group.tabs.reverse()` + `gBrowser.ungroupTab` + `#dispatchItemEvent`
    /// (lines 1160-1165) and `resetTabState(tab, true)` (lines 1171-1173); no DOM,
    /// no `gBrowser`, no events. No original code copied.
    ///
    /// Out-of-bounds `group_index` is a no-op (original would throw on
    /// `undefined.tabs`, line 1160; this safe divergence guarantees no panic).
    /// No `unsafe`, no bounds panic, no arithmetic overflow.

    /// `resetTabState(tab, forUnsplit)` core: `tab.splitView=false`. DOM attribute/header/style/listener omitted.
    /// `for_unsplit` does not affect `splitView` in original; `docShellIsActive=false` when `!forUnsplit` omitted.
    pub fn reset_tab_state(&mut self, tab: &str, _for_unsplit: bool) {
        self.split_view_tabs.remove(tab);
    }

    /// `applyGridToTabs(tabs)` core: `tab.splitView=true`. DOM `setAttribute`/`_createHeader`/`styleContainer` omitted.
    pub fn apply_grid_to_tabs(&mut self, tabs: &[String]) {
        for t in tabs {
            if !t.is_empty() {
                self.split_view_tabs.insert(t.clone());
            }
        }
    }

    /// `existingSplitTab = tabs.find(tab => tab.splitView);` from `splitTabs`.
    /// `tab.splitView` is modeled as membership in `_data` (`split_tabs` marks tabs).
    pub fn existing_split_tab(&self, tabs: &[String]) -> Option<String> {
        tabs.iter()
            .find(|t| self.data.iter().any(|g| g.tabs.iter().any(|x| x == *t)))
            .cloned()
    }

    /// `splitTabs` clean-room core (no DOM/gBrowser/gZenGlanceManager).
    /// Original filters `!hidden && !zen-empty-tab`, maps glance parent, removes duplicates.
    /// Here `tabs` are already ids; `filter_split_tabs` extracted for testing.
    pub fn split_tabs(
        &mut self,
        tabs: Vec<String>,
        grid_type: Option<String>,
        initial_index: i32,
    ) -> Option<SplitData> {
        if !self.can_split {
            return None;
        }
        let tab_index_to_use = initial_index.max(0) as usize;
        let filtered = filter_split_tabs(tabs, self.max_tabs);
        if filtered.len() < 2 {
            return None;
        }
        let grid = grid_type.unwrap_or_else(|| "grid".to_string());
        let layout_tree = self.calculate_layout_tree(filtered.clone(), &grid);
        let data = SplitData {
            tabs: filtered,
            grid_type: grid,
            layout_tree,
        };
        self.data.push(data.clone());
        let _ = tab_index_to_use; // gBrowser.selectedTab = tabs[tabIndexToUse] ?? tabs[0]; DOM omitted
        self.data.last().cloned()
    }

    /// `removeTabFromGroup` clean-room `_data` core.
    /// No DOM/`resetTabState`/`gBrowser`/`#dispatchItemEvent`.
    pub fn remove_tab_from_group(&mut self, tab: &str, group_index: Option<usize>) {
        let group_index = match group_index {
            Some(i) => i,
            None => match self
                .data
                .iter()
                .position(|g| g.tabs.iter().any(|t| t == tab))
            {
                Some(i) => i,
                None => return,
            },
        };
        if group_index >= self.data.len() {
            return;
        } // groupIndex <0 no-op; no panic
        let tab_index = match self.data[group_index].tabs.iter().position(|t| t == tab) {
            Some(i) => i,
            None => return,
        };
        if self.data[group_index].tabs.len() < 3 {
            // remove all remaining + group; DOM reset omitted
            self.remove_group(group_index);
        } else {
            self.data[group_index].tabs.remove(tab_index);
            // resetTabState(tab,...) DOM omitted; gBrowser.ungroupTab omitted
            // applyGridLayout caller can invoke apply_grid_layout on layout_tree
        }
    }

    pub fn remove_group(&mut self, group_index: usize) {
        if group_index >= self.data.len() {
            return;
        }
        let idx = group_index as i64;
        if self.current_view == idx {
            // Original `deactivateCurrentSplitView()` -> `currentView = -1`.
            self.current_view = -1;
        } else if self.current_view > idx {
            self.current_view -= 1;
        }
        self.data.remove(group_index);
    }
}

/// Pure filtering from `splitTabs`: skip empties / `zen-empty-tab`, remove duplicates, cap `MAX_TABS`.
pub fn filter_split_tabs(tabs: Vec<String>, max_tabs: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for t in tabs {
        if t.is_empty() {
            continue;
        }
        if t == "zen-empty-tab" {
            continue;
        }
        if out.iter().any(|x| *x == t) {
            continue;
        }
        out.push(t);
        if out.len() >= max_tabs {
            break;
        }
    }
    out
}

/// `applyGridToTabs` + `resetTabState`. no DOM.
pub fn split_view_tab_mark(splitter: &mut ZenViewSplitter, tab: &str, split_view: bool) {
    if split_view {
        splitter.split_view_tabs.insert(tab.to_string());
    } else {
        splitter.split_view_tabs.remove(tab);
    }
}

/// Requested effects from original `activateSplitView`; no DOM/gBrowser/event is fabricated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SplitViewActivation {
    pub old_view: i64,
    pub new_view: i64,
    pub reset: bool,
    pub deactivate_current_split_view: bool,
    pub remove_splitters: bool,
    pub apply_grid_layout: bool,
    pub set_tabs_doc_shell_state: bool,
    pub toggle_wrapper_display: bool,
    pub split_view_activated: bool,
}

/// Clean-room `activateSplitView(splitData, reset=false)` core.
///
/// `splitData` identity is `_data.indexOf(splitData)`; unknown data => `-1`.
/// Old current view is deactivated in core by `current_view=-1` before `current_view=new_view`; no DOM reset.
/// `applyGridToTabs` then `applyGridLayout`; `setTabsDocShellState`/`toggleWrapperDisplay` are requested, not fabricated.
#[must_use]
pub fn activate_split_view(
    splitter: &mut ZenViewSplitter,
    split_data: &SplitData,
    reset: bool,
) -> SplitViewActivation {
    let old_view = splitter.current_view;
    let new_view = splitter
        .data
        .iter()
        .position(|data| data == split_data)
        .map(|index| index as i64)
        .unwrap_or(-1);
    let deactivate_current_split_view = old_view >= 0 && old_view != new_view;
    if deactivate_current_split_view {
        splitter.current_view = -1;
    }
    splitter.current_view = new_view;
    splitter.apply_grid_to_tabs(&split_data.tabs);
    let apply_grid_layout = split_data.layout_tree.is_some();
    if let Some(layout_tree) = split_data.layout_tree {
        splitter.nodes.apply_grid_layout(layout_tree);
    }
    SplitViewActivation {
        old_view,
        new_view,
        reset,
        deactivate_current_split_view,
        remove_splitters: reset,
        apply_grid_layout,
        set_tabs_doc_shell_state: true,
        toggle_wrapper_display: true,
        split_view_activated: true,
    }
}
