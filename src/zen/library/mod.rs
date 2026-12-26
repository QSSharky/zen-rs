// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub mod toggle_tab_hidden;
pub mod zen_library;
pub use toggle_tab_hidden::{
    toggle_tab_hidden, ToggleTabHiddenInput, ToggleTabHiddenUpdate, HIDDEN_TABS_PREF,
};
pub use zen_library::ZenLibrarySection;
pub use zen_library::{
    active_section, active_tab, animate, covers_window_buttons, create_render_root,
    has_adopted_buttons, hidden_tabs, is_compact_mode, is_hidden, is_library_open,
    is_library_slightly_open, library_on_right, library_progress, open_progress, rail_sections,
    toggle_customizing, AdoptedButtons, SpringConfig, SpringControls, ZenLibrary,
};

// NOTE (B377 — the dup-gate forced split): the B377 dense-4 ports
// live in their OWN module library_ops (ops-конвенция B359/
// B360/B375/B376) — NOT in zen_library.rs, because the tell_section
// impl-stub (zen_library.rs:74) shares the canonical name with the
// Q1391 free-fn port and check-duplicates scans same-file (the
// toggle_tab_hidden precedent: impl method + free fn in DIFFERENT
// files — no same-file duplicate).
pub mod library_ops;
pub use library_ops::{
    attach_wrapper_to_swipe, cancel_idle_cleanup, clear_style_properties, detach_wrapper_of_swipe,
    end_swipe_action, get_instance, hold_sidebar_commands, is_available, refresh_toolbox_width,
    release_sidebar_commands, restore_window_buttons, schedule_idle_cleanup, stop_swipe, teardown,
    tell_section, update_mounted_sections,
};

pub mod zen_library_utils;
pub use zen_library_utils::{
    blocked_text, can_draw_thumbnail, can_retry, content_type_of, download_string, extension_of,
    file_group_of, is_blocked, is_library_copy, join_download_status, media_kind_of, speed_text,
    transfer_text, BlockedDownload, BlockedDownloadError, CanRetryDownload, ConvertedBytes,
    DownloadStringArgs, LibraryCopyTarget, SpeedTextArgs, SpeedTextDownload, ZenLibraryUtils,
    LIBRARY_COPY_ATTRIBUTE,
};

pub mod sections;
pub use sections::*;

pub mod drag_and_drop;
pub use drag_and_drop::*;

pub mod target_for_drop;
pub use target_for_drop::target_for_drop;

pub mod media_preview;
pub use media_preview::{
    fade_out, is_open, item, relative_date, step, Keyframe, MediaPreviewItem, MediaPreviewRoot,
    CHROME_OUT,
};

pub mod widget;
pub use widget::{
    attach_library, badge_download, cancel_download, detach_library, downloads_list_wrapper,
    foot_buttons, is_from_little_window, is_private, join_status, on_created, on_destroyed,
    on_download_added, on_download_batch_ended, on_download_batch_starting, on_download_changed,
    on_download_removed, opens_when_done, parse, preview_url, schedule_close,
    toggle_open_when_done, update_badge_showing, window, BatchEndState, DownloadAddedState,
    DownloadBatchState, DownloadOpenState, DownloadRemovedState, DownloadStack, FootButtons,
    LazyLibraryUtils, LibraryButton, LibraryElement, LibraryList, LibraryWidgetNode, LibraryWindow,
    CLOSE_DELAY_MS,
};

// NOTE (B396 — the B179/B175 module-split precedent): the TWO widget
// Helpers twins (Q1496 `file_name` / Q1500 `icon_url` —
// ZenLibraryWidget.sys.mjs:570/:599) share their canonical names
// with the section-side ports (Q1545 / Q1554 — sections/); the
// parent level does NOT re-export them either (the full module
// path `zen::library::widget::file_name` / `...::icon_url` is the
// reached one — no glob shadowing of the section-side names;
// decision 2026-12-20 A2 — each twin its own test bin).

// NOTE (B179 — the B173/B175 module-split precedent): the TWO
// defineLazyGetter units (Q1329 "appContentWrapper" /
// Q1330 "toastContainer" — ZenLibrary.mjs:42/:46) share the ONE
// canonical name `define_lazy_getter` — each lives in its OWN
// module below; the parent level does NOT re-export either (the
// full module path is the reached one — the B175 affinity plan;
// no glob collision at this level or above).
pub mod lazy_getter_app_content;
pub mod lazy_getter_toast_container;
