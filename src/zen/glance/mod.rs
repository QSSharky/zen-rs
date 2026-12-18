// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub mod lib;
pub mod manager_accessors;
pub mod manager_easing;
pub mod manager_lifecycle;
pub mod manager_link_click_set;
pub mod manager_spring;
pub mod tests;

pub use lib::ZenGlanceManager;
pub use manager_accessors::{
    can_close_glance, check_permit_unload, clear_container_styles, current_browser,
    current_parent_tab, current_tab, detached_browser, get_focused_tab, get_tab_or_glance_child,
    handle_main_command_set, is_glance_enabled_for_search, is_valid_glance_url,
    last_link_click_data, remove_parent_background, store_original_position, DetachedGlanceHost,
    GlanceCloseOptions, GlanceEntry, GlanceNode, GlanceOriginalPosition, GlancePositionRecord,
    LastLinkClickDataStore, LinkClickDataInitial, LinkClickDataPayload, StoreOriginalPositionError,
};
// NOTE (B175 — B173/B169 precedent): `manager_link_click_set::
// last_link_click_data` (the SETTER direction of the Q1228/Q1229 pair)
// is deliberately NOT flat re-exported here: the canonical name would
// collide with the getter above — canonical path only, and the
// setter-side test binary reaches it via its FULL module path.
pub use manager_easing::{ease_out_cubic, spring_ease};
pub use manager_lifecycle::{
    add_element_preview, animate_full_open, animate_glance_closing, animate_glance_opening,
    animate_overlay_buttons, animate_parent_background, animate_parent_background_close,
    animate_sidebar_buttons, close_glance, configure_glance_elements, configure_new_tab,
    create_browser_element, create_closing_data_from_original_position, create_detached_host,
    create_glance_data_from_bookmark, create_glance_preview_element, create_new_overlay_buttons,
    create_tab_options, delete_glance, fill_overlay, finalize_glance_closing,
    finalize_glance_opening, finish_opening_glance, get_element_preview_data,
    handle_confirmation_timeout, handle_element_preview, handle_zen_folder_pinning,
    handle_zen_folder_pinning_for_split, image_bitmap_to_object_url, insert_into_context_menu,
    is_activation_key_pressed, is_glance_load_allowed, manage_tab_close, on_fullscreen_entered,
    on_location_change_open_glance, on_overlay_click, on_tab_close, on_unload,
    open_glance_for_bookmark, open_glance_for_search, open_glance_for_tab,
    prepare_glance_animation, prepare_glance_for_closing, prepare_tab_for_full_open,
    quick_close_glance, quick_open_glance, register_glance, reset_glance_state,
    reset_glance_states, set_animation_state, set_glance_states, setup_event_listeners,
    setup_glance_positioning, setup_observers, setup_preferences, should_open_tab_in_glance,
    split_glance, tab_domains_differ, ZEN_GLANCE_BACKGROUND_SCALE, ZEN_GLANCE_DETACHED_XUL,
    ZEN_GLANCE_OPEN_BOUNCE,
};
// `manager_lifecycle::init` and `manager_lifecycle::observe` are
// deliberately NOT flat re-exported: their canonical names collide
// with the mods module's flat re-exports (`init`, `observe` from
// marketplace — `src/zen/mod.rs` globs both modules) — canonical
// path only (B089 `invalidate` / B109 `calculate_distance` precedent).
// `manager_spring::calculate_distance` is deliberately NOT flat
// re-exported: the canonical name collides with the downloads module's
// METHOD (`src/zen/downloads/lib.rs:25`) — canonical path only
// (B089 `invalidate` precedent).
pub use manager_spring::{
    opening_spring, opening_visual_duration, sample_at, settling, soften_settle, SpringSample,
    GLANCE_OPEN_BOUNCE,
};
