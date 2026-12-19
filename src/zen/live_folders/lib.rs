// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

pub struct ZenLiveFoldersManager {
    live_folders: HashMap<String, LiveFolder>,
    dismissed_items: HashSet<String>,
    window: Option<String>,
}

pub struct LiveFolder {
    pub id: String,
    pub type_: String,
    pub state: LiveFolderState,
    pub tabs_state: Vec<TabsState>,
    pub manager: Arc<ZenLiveFoldersManager>,
}

pub struct LiveFolderState {
    pub interval: u64,
    pub last_fetched: u64,
    pub options: HashMap<String, String>,
    pub last_error_id: Option<String>,
}

pub struct TabsState {
    pub item_id: String,
    pub label: String,
}

impl ZenLiveFoldersManager {
    pub fn new() -> Self {
        Self {
            live_folders: HashMap::new(),
            dismissed_items: HashSet::new(),
            window: None,
        }
    }

    pub fn get_folder_for_live_folder(&self, _live_folder: &LiveFolder) -> Option<String> {
        // Mocked
        None
    }

    pub fn save_state(&self) {
        // Mocked
    }

    pub async fn restore_state(&self) {
        // Mocked
    }
}

/// Clean-room port of `getFolder(id)` (`getFolder`, `ZenLiveFoldersManager.sys.mjs:201-203`, Q1848)
/// details: archive/FUNCTIONS_modules_B045.md.
pub fn get_folder<'a>(
    live_folders: &'a HashMap<String, LiveFolder>,
    id: &str,
) -> Option<&'a LiveFolder> {
    live_folders.get(id)
}

/// Clean-room port of `makeCompositeId(folderId, itemId)` (`makeCompositeId`, `ZenLiveFoldersManager.sys.mjs:606-608`, Q1860)
/// details: archive/FUNCTIONS_modules_B047.md.
pub fn make_composite_id(folder_id: &str, item_id: &str) -> String {
    format!("{folder_id}:{item_id}")
}

/// Clean-room `storePath()` getter (`storePath`, `ZenLiveFoldersManager.sys.mjs:612-614`, Q1861 — head of the
/// details: archive/FUNCTIONS_modules_B045.md.
#[must_use]
pub fn store_path(
    profile_dir: &str,
    save_filename: &str,
    join: impl FnOnce(&str, &str) -> String,
) -> String {
    join(profile_dir, save_filename)
}
