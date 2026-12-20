// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub mod github_provider;
pub mod lib;
pub mod live_folder;
pub mod rss_provider;
pub mod tests;

pub use github_provider::build_search_options;
pub use lib::{
    apply_default_state_values, get_folder, make_composite_id, read_state_from_disk, store_path,
    write_state_to_disk, FolderStateValues, LiveFolder, LiveFolderState, TabsState,
    ZenLiveFoldersManager, DEFAULT_FETCH_INTERVAL,
};
pub use live_folder::*;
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
