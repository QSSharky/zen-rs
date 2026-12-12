// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use std::collections::HashMap;
use std::sync::Arc;

pub struct ZenMigrationUtils {
    pub last_imported_space_count: usize,
}

impl ZenMigrationUtils {
    pub fn new() -> Self {
        Self {
            last_imported_space_count: 0,
        }
    }

    pub fn import_items(
        &self,
        items: Vec<MigrationItem>,
        _win: &str,
        options: MigrationOptions,
    ) -> Result<(), String> {
        // Mocked
        Ok(())
    }

    pub fn flatten_tabs(&self, items: Vec<MigrationItem>) -> Vec<MigrationItem> {
        let mut result = Vec::new();
        for item in items {
            if item.item_type == "folder" {
                result.extend(self.flatten_tabs(item.items));
            } else {
                result.push(item);
            }
        }
        result
    }

    pub fn apply_items(
        &self,
        _win: &str,
        items: Vec<MigrationItem>,
        workspace_id: String,
        _parent_folder: Option<String>,
        depth: usize,
        context: MigrationContext,
    ) {
        // Mocked
    }

    pub fn create_lazy_tab(
        &self,
        _win: &str,
        _item: &MigrationItem,
        container_tab_id: usize,
    ) -> String {
        // Mocked
        "tab_id".to_string()
    }

    pub fn pin_tab_into(
        &self,
        _win: &str,
        _tab: &str,
        workspace_id: &str,
        parent_folder: Option<&str>,
    ) {
        // Mocked
    }

    pub fn filter_arc_plan(&self, plan: Arc<ArcPlan>, _profile_id: &str) -> Arc<ArcPlan> {
        // Mocked
        plan
    }

    pub fn parse_arc_sidebar(&self, _json: &str) -> Arc<ArcPlan> {
        // Mocked
        Arc::new(ArcPlan::default())
    }

    pub fn apply_arc_sidebar(
        &self,
        _plan: Arc<ArcPlan>,
        _win: &str,
        context: MigrationContext,
    ) -> Result<(), String> {
        // Mocked
        Ok(())
    }

    pub fn container_id_for_arc_profile(&self, _profile_id: &str) -> usize {
        // Mocked
        0
    }
}

pub struct MigrationItem {
    pub item_type: String,
    pub title: Option<String>,
    pub url: Option<String>,
    pub items: Vec<MigrationItem>,
}

pub struct MigrationOptions {
    pub workspace_id: Option<String>,
    pub max_tabs: Option<usize>,
}

pub struct MigrationContext {
    pub budget: Option<Budget>,
    pub container_tab_id: usize,
}

pub struct Budget {
    pub remaining: usize,
}

#[derive(Default)]
pub struct ArcPlan {
    pub favorites: Vec<String>,
    pub spaces: Vec<String>,
}
