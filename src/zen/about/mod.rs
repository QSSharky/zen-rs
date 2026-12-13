// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub mod lib;
pub mod update_ops;
pub use lib::*;
pub use update_ops::{
    add_event_listener, arch, build_date, build_info, check_for_updates, copy_build_info, destroy,
    init_links, init_updater, init_version, is_rolling_version, manual_update_url,
    on_update_status, open_link, release_notes_url, restart_to_update, show, start_download,
    stop_update_checks, update, update_version, ShowOptions, UpdateAction, UpdateRow,
    UpdateStatusIds, UpdateTextArgs, VersionArgs, VersionKeyListener, CHECKING_MIN_DISPLAY_MS,
    COPIED_HINT_MS,
};

#[cfg(test)]
mod tests;
