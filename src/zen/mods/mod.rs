// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub mod lib;
pub mod marketplace;
pub mod marketplace_child;
pub mod marketplace_parent;
pub mod tests;

pub use lib::{
    get_stylesheet_path_for_mod, handle_disable_mods, mods_data_file, mods_root_path,
    style_sheet_path, update_pref, ZenMods,
};
pub use marketplace::{
    build_mods_list, check_for_theme_updates, check_for_update_click, disable_mod, enable_mod,
    export_themes, import_themes, init, init_disable_all, init_import_export, mods_list, observe,
    promise, remove_mod, FileImportEvent, FileImportOutcome, FileImportResolution, ModEntry,
    ModOption, ModPreference, DEBOUNCE_DELAY_MS, IMPORT_TIMEOUT_MS, TOGGLE_REENABLE_TIMEOUT_MS,
};
pub use marketplace_child::{
    action_button, action_button_uninstall, add_buttons, ActionButton, AddButtonsOutcome,
    ACTION_BUTTON_ID, ACTION_BUTTON_UNINSTALL_ID,
};
pub use marketplace_parent::{mods_manager, update_child_processes, ModChangedPayload};
