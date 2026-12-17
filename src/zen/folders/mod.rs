// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
// B145: the array-callback cluster ports (map/for_each/sort/
// filter — generic names; NO folders-level re-export — the
// zen glob would collide with the boosts `for_each`;
// module-path access only, the B131/#27 precedent).
pub mod callbacks_ops;
pub mod css_value;
pub mod folder_component;
pub mod folders_manager;
pub mod folders_ops;
pub mod format_time;
// B149: the folder-icon family (updateFolderIcon,
// changeFolderUserIcon, setFolderUserIcon — ZenFolders.mjs).
pub mod icon_ops;
// B146: the folder-actions context-menu listener cluster
// (add_event_listener ×3 sites — generic name; NO folders-level
// re-export — four `add_event_listener` already exist across the
// zen-glob modules; module-path access only, the B145 precedent).
pub mod menu_listeners_ops;
pub mod tab_event_handlers;
pub mod tabs_popup;
pub mod zen_folder;
pub mod zen_folder_pinned;

pub use css_value::{to_css_value, CssPropertyValue};
pub use folder_component::ZenFolderComponent;
pub use folders_manager::ZenFoldersManager;
pub use folders_ops::{
    after_animate, after_margin_top, animate_group_move, animation_finished,
    calculate_height_shift, can_drop_element, cancel_popup_timer, change_folder_to_space,
    collect_group_items, depth, finished_animating, flush_collapsed_relayout,
    group_is_collapsible_pins, is_inside_collapsed_subfolder, measure, measure_collapsed_shift,
    normalize_group_items, queue_collapsed_relayout, relayout_collapsed_folders, reveal_folder,
    set_all_folders_collapsed, settle_animation, should_tab_be_active, style_cleanup,
};
// B161: map (Q1173 — the collectGroupItems map callback) lives in
// folders_ops but is NOT folders-level re-exported — a `map` is
// already re-exported/defined (callbacks_ops Q1146; boosts
// candidates); module-path access only, the B145/B150 precedent.
// B150: promise (Q1140 — the #animationFinished executor) lives in
// folders_ops but is NOT folders-level re-exported — a `promise`
// is already re-exported from mods (marketplace Q0013) via the
// zen glob; module-path access only, the B145/B146/B148 precedent.
pub use format_time::format_relative_time;
pub use icon_ops::{
    change_folder_user_icon, set_folder_user_icon, update_folder_icon, FolderIconPickerOptions,
};
// B148: handle_event (Q1121 — the event dispatcher) lives in
// tab_event_handlers but is NOT folders-level re-exported —
// three `handle_event` already exist across the zen-glob modules
// (spaces/space_element.rs, boosts/zap_overlay_ops.rs,
// window_drag/actors/child.rs); module-path access only, the
// B145/B146 precedent.
pub use tab_event_handlers::{
    handle_tab_pin, handle_tab_unpin, on_folder_grouped, on_folder_ungrouped,
    on_tab_group_collapse, on_tab_group_create, on_tab_group_expand, on_tab_grouped, on_tab_open,
    on_tab_pinned, on_tab_ungrouped, on_tab_unpinned,
};
// B151: handle_popup_hidden (Q1154) lives in tabs_popup but is
// NOT folders-level re-exported — one `handle_popup_hidden`
// already exists in spaces/space_element.rs:880 (zen-glob);
// module-path access only, the B145/B146/B148 precedent.
pub use tabs_popup::{
    init_tabs_popup, on_search_input, search_popup_options, should_appear_on_tab_search,
    SearchPopupOptions, TabsPopupInput, TabsPopupItem, TabsPopupResult,
};
// B155: init (Q1112 — the nsZenFolders lifecycle) lives in
// zen_folder but is NOT folders-level re-exported — the mods
// module flat re-exports `init` (marketplace, `src/zen/mods/mod.rs:18`)
// and `src/zen/mod.rs` globs both modules; module-path access
// only, the B089/B109/glance-init precedent.
// B157: connected_callback (Q1087 — the nsZenFolder lifecycle)
// lives in zen_folder but is NOT folders-level re-exported —
// the spaces module flat re-exports `connected_callback`
// (`src/zen/spaces/mod.rs:108`) and `src/zen/mod.rs` globs both
// modules; module-path access only, the B151/B155-init
// precedent.
pub use zen_folder::{
    active_groups, active_space_folders, active_tabs, add_tabs, all_items, all_items_recursive,
    child_active_groups, collapse_all_folders, collapsed_margin_offset, create_subfolder,
    expand_all_folders, folder_animation_duration, folder_reveal_duration, group,
    highlight_group_on_drag_over, icon, icon_url, init_event_listeners, init_move_tab_to_folder,
    is_zen_folder, on_click, on_tab_select, rename, reset_button, root_most_collapsed_folder,
    ungroup_tabs_from_active_groups, unload_all_active_tabs, unload_all_tabs, unpack_tabs,
    ActiveTabsFolder, FolderElement, FolderEvent, FolderGroup, FolderIcon, ZenFolderHandle,
};
pub use zen_folder_pinned::{PinnedSetterDisposition, ZenFolderPinned};
