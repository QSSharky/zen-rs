// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub mod github_provider;
pub mod lib;
pub mod live_folder;
pub mod manager_ops;
pub mod rss_provider;
pub mod tests;

pub use github_provider::build_search_options;
pub use lib::{
    apply_default_state_values, get_folder, make_composite_id, read_state_from_disk, store_path,
    write_state_to_disk, FolderStateValues, LiveFolder, LiveFolderState, TabsState,
    ZenLiveFoldersManager, DEFAULT_FETCH_INTERVAL,
};
pub use live_folder::*;
// B401 manager-триада: `handle_event` (Q1843) is NON-FLAT — the
// name collides repo-wide (the canonical path
// zen::live_folders::manager_ops::handle_event — the B167/B179
// pattern); `on_command` (Q1844) / `delete_folder` (Q1853) /
// `save_state` (Q1864) plus the `SaveStateRecord` carrier are
// flat (unique repo-wide — the lib.rs `save_state` stub METHOD
// does not collide: methods are not in the glob namespace).
// B410 event-tail + sync-data пара: `observe` (Q1842) is NON-FLAT
// — the name collides repo-wide (7 definitions: boosts (4),
// marketplace, glance, sync, tracker — the B401 handle_event
// pattern; canonical path zen::live_folders::manager_ops::observe);
// `on_action_button_click` (Q1846) / `on_tab_group_removed` (Q1847
// — the sessionstore namesake is a METHOD, not in the glob
// namespace) / `get_syncable_folder_data` (Q1849) /
// `adopt_synced_folder` (Q1850) plus the `SyncableState` /
// `SyncableEnvelope` carriers are flat (unique repo-wide).
// B411 item-tail + charset-пара (live_folder.rs, через глоб выше):
// `refresh` (Q1827) / `stop` (Q1829) / `fetch_live_folder` (Q1830) /
// `sniff_charset` (Q1836) / `normalize_and_validate_encoding_label`
// (Q1837) plus the `LiveFolderItems` carrier are flat (unique
// repo-wide); the item-side `on_action_button_click` (Q1833 — the
// l10n-attribute dispatcher) is NON-FLAT — the FLAT name is OWNED by
// the B410 manager-side port (the explicit re-export below shadows
// the live_folder glob — the B355/B398 glob-collision precedent);
// canonical item-side path:
// zen::live_folders::live_folder::on_action_button_click (the B401
// handle_event / B410 observe pattern).
pub use manager_ops::{
    adopt_synced_folder, delete_folder, get_syncable_folder_data, on_action_button_click,
    on_command, on_tab_group_removed, save_state, SaveStateRecord, SyncableEnvelope, SyncableState,
};
// B355 RSS-provider family: four names flat re-exported (unique
// repo-wide); `options` (Q1893) is NOT flat — it collides at the
// zen::live_folders glob level with the live_folder stub `options`
// (Q1831 — the on_tab_ungrouped non-flat precedent); access via
// `rss_provider::options`.
// B398: the THIRD `options` — the GithubLiveFolder getter
// (Q1881 — decision B7, morning review 2026-12-20): NON-FLAT
// across the board (the glob-collision trio Q1831/Q1893/Q1881) —
// access via `github_provider::options` (no flat re-export — the
// B355 precedent extended).
pub use rss_provider::{
    build_item_limit_options, build_radio_option, build_time_range_options, serialize,
    LiveFolderOption, RadioOption, RssSerializedState, SettingsOption,
};
