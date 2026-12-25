// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub mod lib;
pub mod lifecycle;
pub mod marketplace;
pub mod marketplace_child;
pub mod marketplace_parent;
pub mod tests;

pub use lib::{
    compare_versions, compose_mod_api_url, get_stylesheet_path_for_mod, handle_disable_mods,
    mods_data_file, mods_root_path, sanitize_mod_name, style_sheet_path, update_pref, ZenMods,
};
// (NOTE — B242: the twin canonical names `enable_mod`/`disable_mod`
// in lifecycle.rs are NOT re-exported at the mods level —
// marketplace.rs already carries them (the gZenMarketplaceManager
// ports of zen-settings.js:173-183, Q0010/Q0011 — the boosts
// get_element_by_id precedent); the lifecycle twins are reached by
// the FULL path zen::mods::lifecycle::enable_mod / ::disable_mod.
// NOTE — B202: `remove_mod` (Q2032, ZenMods.mjs:580) joins the
// same twins rule — marketplace.rs carries the flat name (Q0009
// zen-settings.js:167, the B061 era); the lifecycle twin is
// reached by zen::mods::lifecycle::remove_mod. The B202 additions
// WITHOUT twin — get_mods / trigger_mods_update /
// check_for_mod_changes (+ the ModsRead / ModsAnswer carriers) —
// ARE flat-exported, the is_mod_installed / update_mods precedent.)
pub use lifecycle::{
    check_for_mod_changes, get_mods, is_mod_installed, trigger_mods_update, update_mods,
    ModsAnswer, ModsRead,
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
