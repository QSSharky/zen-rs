// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use std::collections::HashMap;

pub struct ZenSessionManager {
    sidebar_without_cloning: Option<HashMap<String, String>>,
}

impl ZenSessionManager {
    pub fn new() -> Self {
        Self {
            sidebar_without_cloning: None,
        }
    }

    pub fn on_new_empty_session(&self, _window: &str) {
        // Mocked
    }

    pub fn get_cloned_spaces(&self) -> Vec<String> {
        // Mocked
        vec![]
    }

    pub async fn refresh_restored_tabs_state(&self, _window: &str, _session_store_internal: &str) {
        // Mocked
    }
}

/// Opaque carrier for the session-state object stored in the
/// `nsZenSidebarObject` private `#sidebar` slot
/// (`ZenSessionManager.sys.mjs:66`: `#sidebar = {};`).
///
/// The `identity` tag stands for JS reference identity of the stored
/// object; its shape (the session-state fields — spaces, pinned tabs, ...)
/// is unobserved at the `dataWithoutCloning` positions (the getter answers
/// the slot contents as-is, opaque). Model-level carrier: the tag is not an
/// original member — recorded (B013 `GlanceNode` precedent). The observed
/// initial value `{}` (an empty object) is not observable through these
/// getters — the slot always holds an object (the `set data` guard at
/// `:76-77` rejects non-objects), recorded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ZenSidebarState {
    /// Model-level identity tag for the stored object's reference identity
    /// (not an observed member; recorded).
    pub identity: u64,
}

/// Carrier for `nsZenSidebarObject` (`ZenSessionManager.sys.mjs:65-77`),
/// the type of the session manager's `#sidebarObject` field (`:96`:
/// `#sidebarObject = new nsZenSidebarObject();`).
///
/// Observed member: the private `#sidebar` slot (`:66`). The class getters
/// (`data` `:68-70` — clones via `Cu.cloneInto`; `dataWithoutCloning`
/// `:72-74` — as-is) and the `data` setter (`:76-77`) are separate queue
/// positions; this carrier models the instance domain they read.
pub struct ZenSidebarObject {
    sidebar: ZenSidebarState,
}

impl ZenSidebarObject {
    /// Construct from the `#sidebar` slot contents (the injected value —
    /// the initial `{}` is an empty object whose shape is unobserved
    /// through these getters; recorded).
    #[must_use]
    pub const fn new(sidebar: ZenSidebarState) -> Self {
        Self { sidebar }
    }
}

/// Clean-room port: `dataWithoutCloning` getter (`dataWithoutCloning`, `ZenSessionManager.sys.mjs:72-74`, Q1444)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn data_without_cloning(sidebar_object: &ZenSidebarObject) -> ZenSidebarState {
    sidebar_object.sidebar
}

/// Clean-room port: `sidebarWithoutCloning` getter (`sidebarWithoutCloning`, `ZenSessionManager.sys.mjs:471-473`, Q1460)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn sidebar_without_cloning(sidebar_object: &ZenSidebarObject) -> ZenSidebarState {
    data_without_cloning(sidebar_object)
}

/// Clean-room port: `data` getter (`data`, `ZenSessionManager.sys.mjs:68-70`, Q1443). Original observation
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn data(
    sidebar_object: &ZenSidebarObject,
    clone_into: impl FnOnce(ZenSidebarState) -> ZenSidebarState,
) -> ZenSidebarState {
    clone_into(sidebar_object.sidebar)
}

/// Clean-room port: The `data` setter's input domain (`nsZenSidebarObject` `set data`, `ZenSessionManager.sys.mjs:76-81`, Q1445)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarDataValue {
    /// The guard's pass side: `typeof data === "object"` — written to the
    /// `#sidebar` slot.
    Object(ZenSidebarState),
    /// The guard's fail side: a non-object JS value — the original throws
    /// `Error("Sidebar data must be an object")`.
    NotObject,
}

/// The `data` setter's throw side (`ZenSessionManager.sys.mjs:78`),
/// modeled as a `Result` error — the unit itself never panics (the original
/// `throw new Error("Sidebar data must be an object")` becomes `Err`; the
/// observed message is the constant, pinned in tests).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SidebarDataTypeError;

impl SidebarDataTypeError {
    /// The observed error message (`:78`: `throw new Error("Sidebar data
    /// must be an object")`).
    #[must_use]
    pub const fn message(&self) -> &'static str {
        "Sidebar data must be an object"
    }
}

/// Clean-room port: `data` setter (`data`, `ZenSessionManager.sys.mjs:76-81`, Q1445). Original observation
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub fn set_data(
    sidebar_object: &mut ZenSidebarObject,
    data: SidebarDataValue,
) -> Result<(), SidebarDataTypeError> {
    match data {
        SidebarDataValue::Object(state) => {
            sidebar_object.sidebar = state;
            Ok(())
        }
        SidebarDataValue::NotObject => Err(SidebarDataTypeError),
    }
}

/// Fixed session-store file name (observed constant,
/// `ZenSessionManager.sys.mjs:49`).
const FILE_NAME: &str = "zen-sessions.jsonlz4";

/// Clean-room port of the private `storeFilePath` getter (`ZenSessionManager.sys.mjs:130-132`, Q2060)
/// details: archive/FUNCTIONS_modules_B055.md.
#[must_use]
pub fn store_file_path(profile_dir: &str, join: impl FnOnce(&str, &str) -> String) -> String {
    join(profile_dir, FILE_NAME)
}

/// Clean-room port of the private `backupFolderPath` getter (`ZenSessionManager.sys.mjs:134-136`, Q2061)
/// details: archive/FUNCTIONS_modules_B055.md.
#[must_use]
pub fn backup_folder_path(profile_dir: &str, join: impl FnOnce(&str, &str) -> String) -> String {
    join(profile_dir, "zen-sessions-backup")
}

/// Clean-room port of the private `debounceRegeneration` method (`ZenSessionManager.sys.mjs:651-653`, Q2080)
/// details: archive/FUNCTIONS_modules_B056.md.
pub fn debounce_regeneration(arm: impl FnOnce()) {
    arm()
}
