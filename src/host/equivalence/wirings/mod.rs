// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The wiring bodies of the equivalence engine — the per-port seam
//! decompositions live in the FAMILY modules (`folders`,
//! `library`, `library_sections`, `spaces` — ONE file per family,
//! the review-27 watch plan); this module keeps the shared delta
//! machinery (the compare helpers + the merge + the verdict
//! collapse) and re-exports the wiring entries for the registry
//! dispatch.

mod about;
mod boosts_editor;
mod boosts_manager;
mod child_ops;
mod common_utils;
mod compact_mode;
mod content_handler_child;
mod content_handler_parent;
mod download_animation;
mod emoji_ops;
mod essentials_promo;
mod folders;
mod github_provider;
mod glance;
mod initialized_promise;
mod library;
mod library_sections;
mod little_window;
mod live_folder;
mod media_controller;
mod migration_utils;
mod mods_marketplace;
mod parent_ops;
mod pgo_training;
mod pinned_tab_manager;
mod profile_migrators;
mod progress_bar;
mod routing;
mod rss_provider;
mod search;
mod selector_ops;
mod session_manager;
mod settings_primitives;
mod settings_shortcuts;
mod share_client;
mod share_dialog;
mod share_manager;
mod space_creation;
mod space_element;
mod spaces;
mod spaces_swipe;
mod split_view;
mod startup_delegates;
mod sync;
mod sync_applier;
mod sync_ops;
mod theme_modifier;
mod toasts;
mod tokens;
mod ui_component;
mod ui_manager;
mod ui_migration;
mod urlbar;
mod vertical_tabs;
mod welcome;
mod widget;
mod window_drag_child;
mod window_drag_parent;
mod window_sync;
mod zap_bar;
mod zap_dissolve;
mod zap_overlay;
mod zen_drag_and_drop;
mod zen_folder;
mod zen_kbs;
mod zen_live_folders;
mod zen_mods;
mod zen_settings;

pub(super) use about::{
    wire_about_add_event_listener, wire_about_arch, wire_about_build_date, wire_about_build_info,
    wire_about_check_for_updates, wire_about_copy_build_info, wire_about_destroy,
    wire_about_init_links, wire_about_init_updater, wire_about_init_version,
    wire_about_is_rolling_version, wire_about_manual_update_url, wire_about_on_update_status,
    wire_about_open_link, wire_about_release_notes_url, wire_about_restart_to_update,
    wire_about_show, wire_about_start_download, wire_about_stop_update_checks, wire_about_update,
    wire_about_update_version,
};
pub(super) use boosts_editor::{
    wire_boosts_editor_add_picker_observer, wire_boosts_editor_append_code,
    wire_boosts_editor_common_fonts, wire_boosts_editor_delete_boost,
    wire_boosts_editor_disable_all_pickers, wire_boosts_editor_fetch_font_list,
    wire_boosts_editor_handle_close, wire_boosts_editor_init_arc_svg,
    wire_boosts_editor_init_color_picker, wire_boosts_editor_init_fonts,
    wire_boosts_editor_insert_code, wire_boosts_editor_is_dark_mode,
    wire_boosts_editor_kill_other_editor_instances, wire_boosts_editor_linked_browser,
    wire_boosts_editor_load_boost, wire_boosts_editor_observe,
    wire_boosts_editor_on_boost_case_pressed, wire_boosts_editor_on_boost_size_pressed,
    wire_boosts_editor_on_close_pressed, wire_boosts_editor_on_code_back_button_pressed,
    wire_boosts_editor_on_code_button_pressed, wire_boosts_editor_on_code_editor_change,
    wire_boosts_editor_on_color_option_change, wire_boosts_editor_on_focus_button_pressed,
    wire_boosts_editor_on_font_button_click, wire_boosts_editor_on_font_change,
    wire_boosts_editor_on_font_dropdown_select, wire_boosts_editor_on_inspector_button_pressed,
    wire_boosts_editor_on_load_boost_click, wire_boosts_editor_on_mouse_down,
    wire_boosts_editor_on_mouse_move, wire_boosts_editor_on_mouse_up,
    wire_boosts_editor_on_picker_button_pressed, wire_boosts_editor_on_picker_picked_callback,
    wire_boosts_editor_on_save_boost_click, wire_boosts_editor_on_share_boost_pressed,
    wire_boosts_editor_on_theme_picker_click, wire_boosts_editor_on_toggle_disable,
    wire_boosts_editor_on_toggle_invert, wire_boosts_editor_on_update_code_button_visual,
    wire_boosts_editor_on_update_picker_button_visual,
    wire_boosts_editor_on_update_picker_observer, wire_boosts_editor_on_update_zap_button_visual,
    wire_boosts_editor_on_update_zap_value, wire_boosts_editor_on_zap_button_pressed,
    wire_boosts_editor_open_advanced_color_options, wire_boosts_editor_remove_picker_observer,
    wire_boosts_editor_reset_boost, wire_boosts_editor_resolve_font_slot,
    wire_boosts_editor_save_boost, wire_boosts_editor_set_dot_pos,
    wire_boosts_editor_set_secondary_dot_pos, wire_boosts_editor_shuffle_boost,
    wire_boosts_editor_to_xy, wire_boosts_editor_uninit, wire_boosts_editor_uninit_color_picker,
    wire_boosts_editor_update_all_visuals, wire_boosts_editor_update_arc_fill,
    wire_boosts_editor_update_button_toggle_visuals, wire_boosts_editor_update_case_button_visuals,
    wire_boosts_editor_update_circle_radius,
    wire_boosts_editor_update_color_control_slider_visuals, wire_boosts_editor_update_color_scheme,
    wire_boosts_editor_update_current_boost, wire_boosts_editor_update_dot,
    wire_boosts_editor_update_font_button_visuals, wire_boosts_editor_update_size_button_visuals,
    wire_boosts_editor_window_import_animation, wire_boosts_editor_zen_boosts_parent,
};
pub(super) use boosts_manager::{
    wire_boosts_manager_add_zap_selector_to_active, wire_boosts_manager_apply_size_override,
    wire_boosts_manager_are_tabs_on_right_side, wire_boosts_manager_boost_data_from_shared,
    wire_boosts_manager_can_boost_site, wire_boosts_manager_clear_zap_selectors_for_active,
    wire_boosts_manager_create_domain_entry, wire_boosts_manager_create_new_boost,
    wire_boosts_manager_css_path, wire_boosts_manager_delete_domain_entry,
    wire_boosts_manager_get_active_boost_id, wire_boosts_manager_get_domain_entry,
    wire_boosts_manager_get_empty_boost_entry, wire_boosts_manager_get_or_create_domain_entry,
    wire_boosts_manager_is_safe_shared_selector, wire_boosts_manager_is_valid_shared_domain,
    wire_boosts_manager_load_active_boost_from_store, wire_boosts_manager_load_boost_from_store,
    wire_boosts_manager_load_boosts_from_store, wire_boosts_manager_make_boost_active_for_domain,
    wire_boosts_manager_notify, wire_boosts_manager_observe, wire_boosts_manager_read_boost_css,
    wire_boosts_manager_read_boosts_from_store, wire_boosts_manager_receive_boost,
    wire_boosts_manager_registered_boost_for_domain,
    wire_boosts_manager_remove_zap_selector_to_active, wire_boosts_manager_sanitize_shared_css,
    wire_boosts_manager_save_boost_to_store, wire_boosts_manager_selectors_for_mode,
    wire_boosts_manager_share_boost, wire_boosts_manager_store_path,
    wire_boosts_manager_sync_all_boosts_to_backend, wire_boosts_manager_sync_boost_to_backend,
    wire_boosts_manager_sync_workspace_accents, wire_boosts_manager_toggle_boost_active_for_domain,
    wire_boosts_manager_update_boost, wire_boosts_manager_update_boost_size_override,
    wire_boosts_manager_write_boost_css, wire_boosts_manager_write_to_disk,
};
pub(super) use child_ops::{
    wire_child_ops_add_event_listeners, wire_child_ops_add_zap_selector,
    wire_child_ops_clear_zap_selectors, wire_child_ops_did_destroy,
    wire_child_ops_disable_picker_mode, wire_child_ops_disable_zap_mode,
    wire_child_ops_get_zap_selectors, wire_child_ops_handle_zap_bar_message,
    wire_child_ops_handle_zap_event, wire_child_ops_has_zap_entries,
    wire_child_ops_host_without_port, wire_child_ops_is_zap_mode_enabled,
    wire_child_ops_matching_focus_selectors, wire_child_ops_on_picker_selection,
    wire_child_ops_remove_event_listeners, wire_child_ops_remove_zap_selector,
    wire_child_ops_send_notify, wire_child_ops_send_to_zap_bar, wire_child_ops_send_zap_bar_update,
    wire_child_ops_start_picking_overlay, wire_child_ops_start_zapping_overlay,
    wire_child_ops_temp_hide_zapped_element, wire_child_ops_temp_show_zapped_element,
    wire_child_ops_toggle_zap_mode,
};
pub(super) use common_utils::{
    wire_common_utils_browsers, wire_common_utils_current_browser,
    wire_common_utils_current_operating_system, wire_common_utils_for_each_window_sync,
    wire_common_utils_foreach_window_as_active, wire_common_utils_is_active_window,
    wire_common_utils_window_is_active,
};
pub(super) use compact_mode::{
    wire_compact_mode_add_has_polyfill_observer, wire_compact_mode_add_mouse_actions,
    wire_compact_mode_can_hide_sidebar, wire_compact_mode_can_hide_toolbar,
    wire_compact_mode_clear_all_hover_states, wire_compact_mode_collapse_tracked_element,
    wire_compact_mode_dispatch_layout_update, wire_compact_mode_get_crossed_edge,
    wire_compact_mode_hide_both, wire_compact_mode_hide_sidebar, wire_compact_mode_hide_toolbar,
    wire_compact_mode_is_sidebar_potentially_open, wire_compact_mode_on_outside_mouse_tracker_exit,
    wire_compact_mode_position_in_bounds, wire_compact_mode_preference,
    wire_compact_mode_should_be_compact, wire_compact_mode_sidebar,
    wire_compact_mode_sidebar_is_on_right, wire_compact_mode_toggle_sidebar,
    wire_compact_mode_update_sidebar_is_on_right,
};
pub(super) use content_handler_child::{
    wire_content_handler_child_action_for_event, wire_content_handler_child_get_target,
    wire_content_handler_child_modifiers_match, wire_content_handler_child_on_keydown,
    wire_content_handler_child_on_mousedown, wire_content_handler_child_send_click_data,
};
pub(super) use content_handler_parent::wire_content_handler_parent_link_data;
pub(super) use download_animation::{
    wire_download_animation_clean_arc_animation, wire_download_animation_clean_box_animation,
    wire_download_animation_clean_box_animation_state,
    wire_download_animation_create_arc_animation_sequence,
    wire_download_animation_ease_in_out_quad,
};
pub(super) use emoji_ops::{
    wire_clear_emojis, wire_emoji_list, wire_get_svgurl, wire_search_input, wire_select_emoji,
    wire_set_allow_none, wire_svg_list,
};
pub(super) use essentials_promo::{
    wire_essentials_promo_connected_callback, wire_essentials_promo_create,
    wire_essentials_promo_remove, wire_essentials_promo_update_pinned_height,
};
pub(super) use folders::{
    wire_can_drop, wire_depth, wire_format_time, wire_is_inside, wire_normalize,
    wire_style_cleanup, wire_update_folder_icon,
};
pub(super) use github_provider::{
    wire_github_provider_build_search_options, wire_github_provider_fetch_items,
    wire_github_provider_options,
};
pub(super) use glance::{
    wire_manager_accessors_can_close_glance, wire_manager_accessors_check_permit_unload,
    wire_manager_accessors_clear_container_styles, wire_manager_accessors_current_browser,
    wire_manager_accessors_current_parent_tab, wire_manager_accessors_current_tab,
    wire_manager_accessors_detached_browser, wire_manager_accessors_get_focused_tab,
    wire_manager_accessors_get_tab_or_glance_child, wire_manager_accessors_handle_main_command_set,
    wire_manager_accessors_is_glance_enabled_for_search,
    wire_manager_accessors_is_valid_glance_url, wire_manager_accessors_last_link_click_data,
    wire_manager_accessors_remove_parent_background,
    wire_manager_accessors_store_original_position, wire_manager_easing_ease_out_cubic,
    wire_manager_easing_spring_ease, wire_manager_lifecycle_add_element_preview,
    wire_manager_lifecycle_animate_full_open, wire_manager_lifecycle_animate_glance_closing,
    wire_manager_lifecycle_animate_glance_opening, wire_manager_lifecycle_animate_overlay_buttons,
    wire_manager_lifecycle_animate_parent_background,
    wire_manager_lifecycle_animate_parent_background_close,
    wire_manager_lifecycle_animate_sidebar_buttons, wire_manager_lifecycle_close_glance,
    wire_manager_lifecycle_configure_glance_elements, wire_manager_lifecycle_configure_new_tab,
    wire_manager_lifecycle_create_browser_element,
    wire_manager_lifecycle_create_closing_data_from_original_position,
    wire_manager_lifecycle_create_detached_host,
    wire_manager_lifecycle_create_glance_data_from_bookmark,
    wire_manager_lifecycle_create_glance_preview_element,
    wire_manager_lifecycle_create_new_overlay_buttons, wire_manager_lifecycle_create_tab_options,
    wire_manager_lifecycle_delete_glance, wire_manager_lifecycle_fill_overlay,
    wire_manager_lifecycle_finalize_glance_closing, wire_manager_lifecycle_finalize_glance_opening,
    wire_manager_lifecycle_finish_opening_glance, wire_manager_lifecycle_get_element_preview_data,
    wire_manager_lifecycle_handle_confirmation_timeout,
    wire_manager_lifecycle_handle_element_preview,
    wire_manager_lifecycle_handle_zen_folder_pinning,
    wire_manager_lifecycle_handle_zen_folder_pinning_for_split,
    wire_manager_lifecycle_image_bitmap_to_object_url, wire_manager_lifecycle_init,
    wire_manager_lifecycle_insert_into_context_menu,
    wire_manager_lifecycle_is_activation_key_pressed,
    wire_manager_lifecycle_is_glance_load_allowed, wire_manager_lifecycle_manage_tab_close,
    wire_manager_lifecycle_observe, wire_manager_lifecycle_on_fullscreen_entered,
    wire_manager_lifecycle_on_location_change_open_glance, wire_manager_lifecycle_on_overlay_click,
    wire_manager_lifecycle_on_tab_close, wire_manager_lifecycle_on_unload,
    wire_manager_lifecycle_open_glance_for_bookmark, wire_manager_lifecycle_open_glance_for_search,
    wire_manager_lifecycle_open_glance_for_tab, wire_manager_lifecycle_prepare_glance_animation,
    wire_manager_lifecycle_prepare_glance_for_closing,
    wire_manager_lifecycle_prepare_tab_for_full_open, wire_manager_lifecycle_quick_close_glance,
    wire_manager_lifecycle_quick_open_glance, wire_manager_lifecycle_register_glance,
    wire_manager_lifecycle_reset_glance_state, wire_manager_lifecycle_reset_glance_states,
    wire_manager_lifecycle_set_animation_state, wire_manager_lifecycle_set_glance_states,
    wire_manager_lifecycle_setup_event_listeners, wire_manager_lifecycle_setup_glance_positioning,
    wire_manager_lifecycle_setup_observers, wire_manager_lifecycle_setup_preferences,
    wire_manager_lifecycle_should_open_tab_in_glance, wire_manager_lifecycle_split_glance,
    wire_manager_lifecycle_tab_domains_differ, wire_manager_link_click_set_last_link_click_data,
    wire_manager_spring_calculate_distance, wire_manager_spring_opening_spring,
    wire_manager_spring_opening_visual_duration, wire_manager_spring_sample_at,
    wire_manager_spring_settling, wire_manager_spring_soften_settle,
};
pub(super) use initialized_promise::{
    wire_initialized_promise_init, wire_initialized_promise_promise_initialized,
};
pub(super) use library::{
    wire_drag_and_drop_landing_supported, wire_drag_and_drop_target_for_drop,
    wire_lazy_getter_app_content, wire_lazy_getter_toast_container,
    wire_library_ops_restore_window_buttons, wire_library_ops_stop_swipe,
    wire_library_ops_tell_section, wire_library_ops_update_mounted_sections,
    wire_media_preview_fade_out, wire_media_preview_is_open, wire_media_preview_item,
    wire_media_preview_relative_date, wire_media_preview_step, wire_toggle_tab_hidden,
    wire_utils_blocked_text, wire_utils_can_draw_thumbnail, wire_utils_can_retry,
    wire_utils_content_type_of, wire_utils_download_string, wire_utils_extension_of,
    wire_utils_file_group_of, wire_utils_is_blocked, wire_utils_is_library_copy,
    wire_utils_join_download_status, wire_utils_media_kind_of, wire_utils_speed_text,
    wire_utils_transfer_text, wire_zen_library_active_section, wire_zen_library_active_tab,
    wire_zen_library_animate, wire_zen_library_close, wire_zen_library_covers_window_buttons,
    wire_zen_library_create_render_root, wire_zen_library_first_updated,
    wire_zen_library_focus_active_section, wire_zen_library_has_adopted_buttons,
    wire_zen_library_hidden_tabs, wire_zen_library_is_compact_mode, wire_zen_library_is_hidden,
    wire_zen_library_is_library_open, wire_zen_library_is_library_slightly_open,
    wire_zen_library_keep_open_while, wire_zen_library_library_on_right,
    wire_zen_library_library_progress, wire_zen_library_on_tab_open,
    wire_zen_library_open_progress, wire_zen_library_rail_sections, wire_zen_library_ready_swipe,
    wire_zen_library_swipe_animation_end, wire_zen_library_toggle_customizing,
};
pub(super) use library_sections::{
    wire_boosts_boost_key, wire_boosts_on_row_click, wire_boosts_on_search_changed,
    wire_boosts_search_placeholder_l10n_id, wire_downloads_active_types,
    wire_downloads_cancel_download, wire_downloads_compute_visible, wire_downloads_copy_file,
    wire_downloads_delete_download_file, wire_downloads_disconnected_callback,
    wire_downloads_do_action, wire_downloads_file, wire_downloads_file_name,
    wire_downloads_file_type, wire_downloads_filter_title_l10n_id, wire_downloads_has_file,
    wire_downloads_hide_download, wire_downloads_icon_url, wire_downloads_is_action_enabled,
    wire_downloads_is_action_shown, wire_downloads_is_missing, wire_downloads_is_pending,
    wire_downloads_join_status, wire_downloads_matches_query, wire_downloads_on_download_added,
    wire_downloads_on_download_batch_ended, wire_downloads_on_download_batch_starting,
    wire_downloads_on_download_changed, wire_downloads_on_download_removed,
    wire_downloads_on_filters_changed, wire_downloads_on_list_scrolled_to_end,
    wire_downloads_on_search_changed, wire_downloads_on_shown, wire_downloads_open_download,
    wire_downloads_opens_when_done, wire_downloads_render_cancel_button,
    wire_downloads_render_progress_ring, wire_downloads_render_show_button,
    wire_downloads_render_subtitle, wire_downloads_schedule_update,
    wire_downloads_search_placeholder_l10n_id, wire_downloads_show_in_folder,
    wire_downloads_tab_menu, wire_downloads_toggle_open_when_done, wire_downloads_updated,
    wire_downloads_when_cutoff, wire_history_active_days_old, wire_history_active_sort,
    wire_history_count_visits, wire_history_filter_title_l10n_id, wire_history_format_day,
    wire_history_format_url, wire_history_on_list_scrolled_to_end, wire_history_on_search_changed,
    wire_history_render_empty, wire_history_render_group_header, wire_history_render_items,
    wire_history_render_visits, wire_history_reset_and_fetch,
    wire_history_search_placeholder_l10n_id, wire_history_showing_closed, wire_history_tabs_by_day,
    wire_history_visit_key, wire_history_without_closed_id, wire_history_without_url,
    wire_media_enable, wire_media_enabled, wire_media_filter_groups,
    wire_media_filter_title_l10n_id, wire_media_kind_for, wire_media_on_filters_changed,
    wire_media_render, wire_media_render_items, wire_media_search_placeholder_l10n_id,
    wire_media_shown, wire_space_routing_cancel_draft_timer, wire_space_routing_close_form,
    wire_space_routing_draft_is_valid, wire_space_routing_edit_route, wire_space_routing_on_escape,
    wire_space_routing_on_search_changed, wire_space_routing_remove_route,
    wire_space_routing_save_draft, wire_space_routing_search_placeholder_l10n_id,
    wire_space_routing_set_default_external, wire_space_routing_space,
    wire_space_routing_space_name, wire_space_routing_start_new_route,
    wire_spaces_section_active_cards, wire_spaces_section_animate_rows,
    wire_spaces_section_auto_scroll, wire_spaces_section_begin_tab_landing,
    wire_spaces_section_cards, wire_spaces_section_cards_width, wire_spaces_section_commit_rename,
    wire_spaces_section_connected_callback, wire_spaces_section_copy_folder_icon,
    wire_spaces_section_copy_for_tab, wire_spaces_section_disconnected_callback,
    wire_spaces_section_done, wire_spaces_section_fill_groups, wire_spaces_section_list,
    wire_spaces_section_mark_resizing, wire_spaces_section_on_end, wire_spaces_section_on_hidden,
    wire_spaces_section_on_library_closing, wire_spaces_section_on_library_opening,
    wire_spaces_section_on_plus_button_click, wire_spaces_section_on_pointer_down,
    wire_spaces_section_on_pointer_move, wire_spaces_section_on_pointer_up,
    wire_spaces_section_on_rename_key_down, wire_spaces_section_on_shown,
    wire_spaces_section_open_actions, wire_spaces_section_open_theme_picker,
    wire_spaces_section_plus_button_width, wire_spaces_section_real_element_for,
    wire_spaces_section_refresh_strips, wire_spaces_section_refresh_strips_now,
    wire_spaces_section_rename_ids, wire_spaces_section_row_positions,
    wire_spaces_section_shift_cards, wire_spaces_section_space_of, wire_spaces_section_update_drag,
    wire_spaces_section_update_library_width, wire_spaces_section_update_scroll_borders,
    wire_spaces_section_updated,
};
pub(super) use little_window::{
    wire_little_window_base_window, wire_little_window_failure_text,
    wire_little_window_is_urlbar_only, wire_little_window_on_view_close,
    wire_little_window_position_at_center, wire_little_window_remember_window_size,
    wire_little_window_shorten_space_name, wire_little_window_stored,
    wire_little_window_user_context_id, wire_little_window_window_size,
};
pub(super) use live_folder::{
    wire_live_folder_fetch_live_folder, wire_live_folder_normalize_and_validate_encoding_label,
    wire_live_folder_on_action_button_click, wire_live_folder_refresh,
    wire_live_folder_request_save, wire_live_folder_sniff_charset, wire_live_folder_stop,
};
pub(super) use media_controller::{
    wire_media_controller_card_for_browser, wire_media_controller_format_seconds_to_time,
    wire_media_controller_front_card, wire_media_controller_has_visible_cards,
    wire_media_controller_ordered_cards, wire_media_controller_sharing_card_for_browser,
};
pub(super) use migration_utils::{
    wire_migration_utils_arc_color, wire_migration_utils_arc_profile_id,
    wire_migration_utils_arc_space_icon, wire_migration_utils_arc_space_theme,
    wire_migration_utils_arc_space_title, wire_migration_utils_bookmark_children_to_items,
    wire_migration_utils_children_of, wire_migration_utils_clamp,
    wire_migration_utils_color_brightness, wire_migration_utils_convert,
    wire_migration_utils_filter_arc_plan, wire_migration_utils_flatten_tabs,
    wire_migration_utils_normalize_url, wire_migration_utils_of_profile,
    wire_migration_utils_pairs, wire_migration_utils_space_theme_from_arc,
};
pub(super) use mods_marketplace::{
    wire_marketplace_child_action_button, wire_marketplace_child_action_button_uninstall,
    wire_marketplace_child_add_buttons, wire_marketplace_parent_mods_manager,
    wire_marketplace_parent_update_child_processes,
};
pub(super) use parent_ops::{
    wire_parent_ops_did_destroy, wire_parent_ops_observe, wire_parent_ops_set_zap_bar_visible,
};
pub(super) use pgo_training::{
    wire_pgo_training_accent, wire_pgo_training_boost, wire_pgo_training_clear_boost,
    wire_pgo_training_command, wire_pgo_training_enter_compact_mode,
    wire_pgo_training_leave_compact_mode, wire_pgo_training_log, wire_pgo_training_now,
    wire_pgo_training_page, wire_pgo_training_toggle_compact_mode,
    wire_pgo_training_top_browsing_context, wire_pgo_training_training_pages,
};
pub(super) use pinned_tab_manager::{
    wire_pinned_tab_manager_add_pinned_tab_listener, wire_pinned_tab_manager_drag_indicator,
    wire_pinned_tab_manager_edit_pinned_url, wire_pinned_tab_manager_expanded_sidebar_mode,
    wire_pinned_tab_manager_get_tab_state, wire_pinned_tab_manager_log,
    wire_pinned_tab_manager_max_essential_tabs, wire_pinned_tab_manager_on_pinned_tab_event,
    wire_pinned_tab_manager_on_reset_pin_button_mouse_out,
    wire_pinned_tab_manager_on_reset_pin_button_mouse_over, wire_pinned_tab_manager_on_tab_click,
    wire_pinned_tab_manager_on_tab_icon_changed, wire_pinned_tab_manager_on_tab_label_changed,
    wire_pinned_tab_manager_remove_tab_containers_dragover_class,
    wire_pinned_tab_manager_reset_pin_changed_url,
};
pub(super) use profile_migrators::{
    wire_profile_migrators_brand_image, wire_profile_migrators_display_name_l10n_id,
    wire_profile_migrators_key,
};
pub(super) use progress_bar::{
    wire_progress_bar_on_location_change, wire_progress_bar_on_state_change,
};
pub(super) use routing::{
    wire_routing_add_route_for_selected, wire_routing_get_empty_route, wire_routing_get_route,
    wire_routing_is_displaying_workspace, wire_routing_is_route_matching,
    wire_routing_is_space_route, wire_routing_normalize_url,
    wire_routing_on_add_selected_to_routing, wire_routing_on_after_add_tab,
    wire_routing_on_before_add_tab, wire_routing_open_space_routing_settings,
    wire_routing_route_startup_tab, wire_routing_route_uri,
    wire_routing_should_defer_tab_selection, wire_routing_should_redirect_navigation,
    wire_routing_should_skip_processing, wire_routing_should_use_route_container,
    wire_routing_takes_external, wire_routing_update_tab_close_count_state,
};
pub(super) use rss_provider::{
    wire_rss_provider_build_item_limit_options, wire_rss_provider_build_radio_option,
    wire_rss_provider_build_time_range_options, wire_rss_provider_fetch_items,
    wire_rss_provider_get_metadata, wire_rss_provider_options, wire_rss_provider_serialize,
};
pub(super) use search::{
    wire_search_active_when_days, wire_search_filter_groups, wire_search_filter_title_l10n_id,
    wire_search_is_filter_active, wire_search_on_filters_changed,
    wire_search_on_list_scrolled_to_end, wire_search_on_search_changed,
    wire_search_placeholder_l10n_id, wire_search_render_filter_option, wire_search_render_footer,
    wire_search_render_items, wire_search_render_panel, wire_search_render_top_button,
    wire_search_toggle_filter, wire_search_when_filter_group,
};
pub(super) use selector_ops::{
    wire_selector_ops_cancel_select, wire_selector_ops_clamp,
    wire_selector_ops_find_best_exact_selector, wire_selector_ops_get_element_by_id,
    wire_selector_ops_get_selection, wire_selector_ops_get_selection_path,
    wire_selector_ops_handle_click, wire_selector_ops_handle_event,
    wire_selector_ops_handle_mouse_move, wire_selector_ops_handle_page_change,
    wire_selector_ops_handle_select, wire_selector_ops_hide_hover_div,
    wire_selector_ops_hide_selector_component, wire_selector_ops_initialize,
    wire_selector_ops_initialize_elements, wire_selector_ops_remove_highlight,
    wire_selector_ops_reset_hover_div, wire_selector_ops_set_selector_component_position,
    wire_selector_ops_set_state, wire_selector_ops_show_highlight,
    wire_selector_ops_show_hover_div, wire_selector_ops_show_selector_component,
    wire_selector_ops_update_highlight, wire_selector_ops_update_path_text_field,
};
pub(super) use session_manager::{
    wire_session_manager_backup_folder_path, wire_session_manager_collect_tabs_data,
    wire_session_manager_collect_used_tabs_from_windows, wire_session_manager_data,
    wire_session_manager_data_without_cloning, wire_session_manager_debounce_regeneration,
    wire_session_manager_filter_unpinned_tabs, wire_session_manager_get_sidebar_data,
    wire_session_manager_is_better_tab_data, wire_session_manager_is_blank_tab_data,
    wire_session_manager_is_window_saveable, wire_session_manager_log,
    wire_session_manager_on_restoring_closed_window, wire_session_manager_should_collect_tab,
    wire_session_manager_should_restore_from_crash,
    wire_session_manager_should_restore_only_pinned, wire_session_manager_sidebar,
    wire_session_manager_sidebar_without_cloning, wire_session_manager_store_file_path,
};
pub(super) use settings_primitives::{
    wire_settings_commit, wire_settings_is_hidden_within, wire_settings_is_toggle,
    wire_settings_matches, wire_settings_on_pane_shown, wire_settings_set_disabled,
    wire_settings_trigger_display, wire_settings_window_type, wire_settings_window_url,
    wire_settings_words,
};
pub(super) use settings_shortcuts::{
    wire_settings_shortcuts_keys, wire_settings_shortcuts_open_extension,
    wire_settings_shortcuts_refresh_row, wire_settings_shortcuts_remove,
    wire_settings_shortcuts_reset, wire_settings_shortcuts_window,
};
pub(super) use share_client::{
    wire_share_client_auth_headers, wire_share_client_base_url, wire_share_client_prune_cache,
};
pub(super) use share_dialog::{
    wire_share_dialog_add_event_listener, wire_share_dialog_boost_data,
    wire_share_dialog_build_smooth_path, wire_share_dialog_describe, wire_share_dialog_distance,
    wire_share_dialog_draw_screenshot, wire_share_dialog_draw_signature,
    wire_share_dialog_get_signature_length, wire_share_dialog_init_signature,
    wire_share_dialog_lifecycle_init, wire_share_dialog_lifecycle_init_captured_site,
    wire_share_dialog_lifecycle_init_icon, wire_share_dialog_lifecycle_init_screenshot_framing,
    wire_share_dialog_lifecycle_on_share_pressed, wire_share_dialog_lifecycle_scale,
    wire_share_dialog_mouse_to_signature_coords, wire_share_dialog_observe,
    wire_share_dialog_on_boost_info_button_pressed, wire_share_dialog_on_get_pressed,
    wire_share_dialog_on_left_pane_button_click, wire_share_dialog_on_right_pane_button_click,
    wire_share_dialog_receive_init, wire_share_dialog_reset_signature,
    wire_share_dialog_serialize_signature, wire_share_dialog_set_screenshot_hidden,
    wire_share_dialog_signature_mouse_down, wire_share_dialog_signature_mouse_move,
    wire_share_dialog_signature_mouse_up, wire_share_dialog_update_pane_button_style,
};
pub(super) use share_manager::{
    wire_share_manager_clear_host_tab_subtitle, wire_share_manager_enabled,
    wire_share_manager_ensure_styles, wire_share_manager_folder, wire_share_manager_gradient_color,
    wire_share_manager_icon, wire_share_manager_import_gradient_color, wire_share_manager_items,
    wire_share_manager_parse_css_color, wire_share_manager_set_host_tab_subtitle,
    wire_share_manager_share_folder, wire_share_manager_share_split_view,
    wire_share_manager_show_create_error, wire_share_manager_split_group, wire_share_manager_tab,
    wire_share_manager_theme,
};
pub(super) use space_creation::{
    wire_space_creation_connected_move_callback, wire_space_creation_current_profile,
    wire_space_creation_elements_to_disable, wire_space_creation_on_profile_command,
    wire_space_creation_on_profile_popup_command, wire_space_creation_previous_workspace_id,
    wire_space_creation_set_current_profile, wire_space_creation_workspace_id,
};
pub(super) use space_element::{
    wire_space_element_active, wire_space_element_add_event_listener,
    wire_space_element_anchor_scroll_to_tab, wire_space_element_can_offer_scroll_to_tab,
    wire_space_element_check_pins_existence, wire_space_element_clear_theme_styles,
    wire_space_element_connected_callback, wire_space_element_disconnected_callback,
    wire_space_element_dispatch_event_from_scrollbox, wire_space_element_follow_own_overflow,
    wire_space_element_group_container, wire_space_element_group_start_element,
    wire_space_element_handle_event, wire_space_element_handle_popup_hidden,
    wire_space_element_has_collapsed_pinned_tabs, wire_space_element_has_pinned_tabs,
    wire_space_element_hide_scroll_to_tab, wire_space_element_inherited_attributes,
    wire_space_element_markup, wire_space_element_move_tab_to_button_markup,
    wire_space_element_new_tab_button, wire_space_element_offer_new_tab_paste_and_search,
    wire_space_element_on_actions_command, wire_space_element_on_gradient_cache_changed,
    wire_space_element_on_indicator_rename_finished, wire_space_element_on_key,
    wire_space_element_on_selected_tab_visibility,
    wire_space_element_open_move_tabs_to_workspace_panel, wire_space_element_overflows,
    wire_space_element_preview_clipboard, wire_space_element_scroll_to_tab_button,
    wire_space_element_set_active, wire_space_element_setup_new_tab_paste_and_search,
    wire_space_element_setup_scroll_to_selected_tab, wire_space_element_show_scroll_to_tab,
    wire_space_element_tab_pin_callback, wire_space_element_toggle,
    wire_space_element_unwatch_new_tab_paste_modifier, wire_space_element_update_overflow,
    wire_space_element_watch_new_tab_paste_modifier, wire_space_element_watch_selected_tab,
    wire_space_element_workspace_uuid,
};
pub(super) use spaces::{
    wire_add_color_to_custom_list, wire_add_custom_color, wire_add_swipe_after_swipe_action,
    wire_add_swipe_destroy_element, wire_add_swipe_ease_in_out, wire_add_swipe_end_swipe,
    wire_add_swipe_library_on_right, wire_add_swipe_on_swipe_animation_end,
    wire_add_swipe_progress, wire_add_swipe_rubber_band, wire_add_swipe_start_swipe,
    wire_add_swipe_swipe_progress, wire_add_swipe_swipe_reset, wire_add_swipe_tabs_on_right,
    wire_base_mix_at, wire_blend_colors, wire_browser_background_element,
    wire_calculate_initial_position, wire_can_be_transparent, wire_color_harmonies,
    wire_color_stop, wire_color_to_rgb, wire_composite_exact, wire_composite_over_underlay,
    wire_contrast_ratio, wire_cycle_texture, wire_editing_workspace_id, wire_fix_theme,
    wire_get_accent_color_for_ui, wire_get_angle_from_position, wire_get_browser_bg,
    wire_get_color_from_position, wire_get_color_harmony_type, wire_get_distance_from_center,
    wire_get_gradient_for_workspace, wire_get_jsonpos, wire_get_most_dominant_color,
    wire_get_native_accent_color, wire_get_primary_color, wire_get_single_rgbcolor, wire_get_theme,
    wire_gradient_signature, wire_handle_dark_mode_change, wire_handle_panel_close,
    wire_handle_panel_open, wire_hex_to_rgb, wire_hsb_to_rgb, wire_interpolate_wave_path,
    wire_invalidate, wire_invalidate_gradient_cache, wire_is_dark_mode, wire_is_mica,
    wire_is_translucent, wire_layer_alpha, wire_layer_intensity, wire_linear_to_srgb,
    wire_luminance, wire_manager_getters_all_pinned_containers,
    wire_manager_getters_all_used_browsers, wire_manager_getters_begin_session_restore_fragments,
    wire_manager_getters_can_collect_session_restore_fragments,
    wire_manager_getters_cancel_swipe_animation, wire_manager_getters_change_to_empty_tab,
    wire_manager_getters_change_workspace, wire_manager_getters_change_workspace_from_command_line,
    wire_manager_getters_change_workspace_shortcut, wire_manager_getters_change_workspace_with_id,
    wire_manager_getters_context_share_workspace, wire_manager_getters_create_workspace_element,
    wire_manager_getters_create_workspace_tabs_section,
    wire_manager_getters_current_window_is_syncing,
    wire_manager_getters_delete_workspace_owned_tabs, wire_manager_getters_find_tab_to_blur,
    wire_manager_getters_finish_switch_animations, wire_manager_getters_fix_ctrl_tab_behavior,
    wire_manager_getters_fix_indicators_names, wire_manager_getters_fix_tab_positions,
    wire_manager_getters_get_active_workspace, wire_manager_getters_get_context_id_if_needed,
    wire_manager_getters_get_current_essentials_container,
    wire_manager_getters_get_current_space_container_id, wire_manager_getters_get_folder_root,
    wire_manager_getters_get_session_restore_fragment, wire_manager_getters_get_workspace_from_id,
    wire_manager_getters_get_workspace_icon, wire_manager_getters_get_workspaces,
    wire_manager_getters_get_workspaces_for_session_store, wire_manager_getters_handle_initial_tab,
    wire_manager_getters_handle_tab_before_remove, wire_manager_getters_hovering_sidebar,
    wire_manager_getters_initialize_empty_tab, wire_manager_getters_initialize_workspace_bookmarks,
    wire_manager_getters_initialize_workspace_navigation,
    wire_manager_getters_is_bookmark_in_another_workspace,
    wire_manager_getters_is_changing_workspace, wire_manager_getters_is_private_window,
    wire_manager_getters_is_workspace_active, wire_manager_getters_log,
    wire_manager_getters_move_tab_to_workspace, wire_manager_getters_observer_function,
    wire_manager_getters_on_before_tab_select, wire_manager_getters_pinned_tab_count,
    wire_manager_getters_pinned_tabs_container, wire_manager_getters_prepare_new_workspace,
    wire_manager_getters_private_window_or_disabled, wire_manager_getters_recurse_folder,
    wire_manager_getters_reorder_workspace, wire_manager_getters_reorganize_tabs_after_welcome,
    wire_manager_getters_resolve_workspace_from_clistring, wire_manager_getters_save_workspace,
    wire_manager_getters_session_restore_anchor, wire_manager_getters_session_restore_container,
    wire_manager_getters_set_animating_background, wire_manager_getters_settle_adopted_tabs,
    wire_manager_getters_shortcut_switch_to, wire_manager_getters_should_animate_essentials,
    wire_manager_getters_should_change_to_tab, wire_manager_getters_should_close_window,
    wire_manager_getters_should_show_containers, wire_manager_getters_should_show_tab,
    wire_manager_getters_should_show_tab_in_current_workspace,
    wire_manager_getters_space_container_id, wire_manager_getters_switch_if_needed,
    wire_manager_getters_tabbox_children, wire_manager_getters_tabbox_children_without_empty,
    wire_manager_getters_tabs_in_containers, wire_manager_getters_unload_all_other_workspaces,
    wire_manager_getters_unload_workspace, wire_manager_getters_unpinned_tabs_in_workspace,
    wire_manager_getters_update_all_tabs_containers, wire_manager_getters_workspace_element,
    wire_manager_getters_workspace_enabled, wire_manager_getters_workspace_has_icon,
    wire_media_query, wire_mix_base, wire_mix_in_linear, wire_mix_in_oklab, wire_oklab_to_rgb,
    wire_on_texture_handler_mouse_down, wire_on_texture_mouse_move, wire_on_texture_mouse_up,
    wire_on_texture_wrapper_click, wire_on_texture_wrapper_wheel,
    wire_open_theme_picker_for_workspace, wire_overlay_layers, wire_paint, wire_paint_alpha,
    wire_painted_stop, wire_parse_sine_path, wire_recalculate_dots, wire_reset_custom_color_list,
    wire_resolve_system_accent_color, wire_rgb_to_oklab, wire_should_be_dark_mode,
    wire_solve_overlay_stop, wire_srgb_to_linear, wire_themed_colors, wire_title_colors,
    wire_to_gamma, wire_to_linear, wire_toolbar_background_element, wire_toolbar_modified_base,
    wire_toolbar_modified_base_raw, wire_toolbar_text_styles, wire_translucent_layer_alpha,
    wire_underlay, wire_window_alpha, wire_workspace_being_edited, wire_wrap,
};
pub(super) use spaces_swipe::wire_spaces_swipe_apply_threshold;
pub(super) use split_view::{
    wire_split_view_activate_split_view, wire_split_view_add_child,
    wire_split_view_add_tab_to_split, wire_split_view_apply_grid_layout,
    wire_split_view_apply_grid_to_tabs, wire_split_view_calculate_drop_side,
    wire_split_view_calculate_hover_side, wire_split_view_calculate_layout_tree,
    wire_split_view_can_open_link_in_split_view, wire_split_view_can_split,
    wire_split_view_context_share_split_view, wire_split_view_create_empty_split,
    wire_split_view_deactivate_current_split_view, wire_split_view_dispatch_item_event,
    wire_split_view_flush_style, wire_split_view_get_split_node_from_tab,
    wire_split_view_handle_tab_browser_discarded, wire_split_view_handle_tab_close,
    wire_split_view_height_in_parent, wire_split_view_on_after_workspace_session_restore,
    wire_split_view_on_tab_select, wire_split_view_opposite_side, wire_split_view_remove_group,
    wire_split_view_remove_node, wire_split_view_remove_tab_from_group,
    wire_split_view_reset_container_style, wire_split_view_reset_tab_state,
    wire_split_view_serialize_node, wire_split_view_split_into_node, wire_split_view_split_tabs,
    wire_split_view_split_view_active, wire_split_view_split_view_browsers,
    wire_split_view_style_container, wire_split_view_swap_field, wire_split_view_swap_nodes,
    wire_split_view_tab_browser_panel, wire_split_view_update_split_view,
    wire_split_view_width_in_parent,
};
pub(super) use startup_delegates::wire_startup_delegates_play_window_sweep_animation;
pub(super) use sync::{
    wire_sync_model_applied_stamp_now, wire_sync_model_builtin_id_for_guid,
    wire_sync_model_canonical_json, wire_sync_model_compute_changed_ids,
    wire_sync_model_context_id_for_guid, wire_sync_model_current_stamp, wire_sync_model_digest_all,
    wire_sync_model_ensure_builtin_container, wire_sync_model_folder_of,
    wire_sync_model_forget_container_guid, wire_sync_model_get_all_record_ids,
    wire_sync_model_guid_for_context_id, wire_sync_model_has_pending_changes,
    wire_sync_model_is_syncable_tab, wire_sync_model_is_tab_record_material,
    wire_sync_model_item_exists, wire_sync_model_note_applied, wire_sync_model_project_record,
    wire_sync_model_projection_context, wire_sync_model_projections, wire_sync_model_record_digest,
    wire_sync_model_register_container_guid, wire_sync_model_sidebar_ready,
    wire_sync_model_sorted_clone, wire_sync_model_sync_log, wire_sync_model_syncable_icon_url,
    wire_sync_model_tab_identity,
};
pub(super) use sync_applier::{
    wire_sync_applier_apply_batch, wire_sync_applier_apply_ordering,
    wire_sync_applier_apply_relative_order, wire_sync_applier_resolve_container_id,
};
pub(super) use sync_ops::{
    wire_sync_ops_allow_skipped_record, wire_sync_ops_change_item_id,
    wire_sync_ops_get_changed_ids, wire_sync_ops_ignore_all, wire_sync_ops_observe,
    wire_sync_ops_on_records_written, wire_sync_ops_reconcile, wire_sync_ops_record_obj,
    wire_sync_ops_set_ignore_all, wire_sync_ops_store_obj, wire_sync_ops_sync_priority,
    wire_sync_ops_track_remaining_changes, wire_sync_ops_tracker_obj, wire_sync_ops_version,
};
pub(super) use theme_modifier::wire_theme_modifier_element_separation;
pub(super) use toasts::{
    wire_toasts_clear_timer, wire_toasts_hide, wire_toasts_schedule_hide,
    wire_toasts_toast_container,
};
pub(super) use tokens::wire_tokens_css_value;
pub(super) use ui_component::{
    wire_ui_component_listen_browser_progress, wire_ui_component_listen_browser_tabs_progress,
};
pub(super) use ui_manager::{
    wire_ui_manager_add_popup_tracking_attribute, wire_ui_manager_animate_spring,
    wire_ui_manager_create_valid_xultext, wire_ui_manager_enable_commands_mode,
    wire_ui_manager_generate_uuidv4, wire_ui_manager_get_open_uilink_where,
    wire_ui_manager_handle_new_tab, wire_ui_manager_hide_toast, wire_ui_manager_is_owner,
    wire_ui_manager_map, wire_ui_manager_matches_close_token, wire_ui_manager_on_urlbar_close,
    wire_ui_manager_on_urlbar_open, wire_ui_manager_remove_popup_tracking_attribute,
    wire_ui_manager_revert_urlbar, wire_ui_manager_show_toast, wire_ui_manager_spring_progress,
    wire_ui_manager_spring_visual_duration, wire_ui_manager_update,
    wire_ui_manager_update_tabs_toolbar,
};
pub(super) use ui_migration::{
    wire_ui_migration_clear_variables, wire_ui_migration_migrate_v2, wire_ui_migration_migrate_v3,
    wire_ui_migration_migrate_v4, wire_ui_migration_migrate_v5, wire_ui_migration_migrate_v7,
    wire_ui_migration_migrate_v8, wire_ui_migration_migrate_v9, wire_ui_migration_version_get,
    wire_ui_migration_version_set,
};
pub(super) use urlbar::{
    wire_urlbar_add_data_to_lazy, wire_urlbar_calculate_fuzzy_score, wire_urlbar_can_copy_url,
    wire_urlbar_database, wire_urlbar_format_value_sync, wire_urlbar_get_deprioritize_index,
    wire_urlbar_get_priority, wire_urlbar_get_view_update, wire_urlbar_handle_urlbar_close,
    wire_urlbar_label_for, wire_urlbar_name, wire_urlbar_register_zen_urlbar_providers,
    wire_urlbar_should_prioritize, wire_urlbar_sort_commands_by_priority,
    wire_urlbar_update_copy_url_button,
};
pub(super) use vertical_tabs::{
    wire_vertical_tabs_actual_window_buttons, wire_vertical_tabs_navigator_toolbox,
    wire_vertical_tabs_rebuild_urlbar_menus, wire_vertical_tabs_toggle_expand,
};
pub(super) use welcome::{
    wire_welcome_back, wire_welcome_back_button, wire_welcome_buttons_container,
    wire_welcome_center_window_on_screen, wire_welcome_clear_browser_elements,
    wire_welcome_clone_engine, wire_welcome_content, wire_welcome_content_container,
    wire_welcome_create_option, wire_welcome_current_page, wire_welcome_get_default_engine,
    wire_welcome_get_engine_by_name, wire_welcome_get_engines, wire_welcome_get_motion,
    wire_welcome_init_specific_engine, wire_welcome_initialize_zen_welcome,
    wire_welcome_lock_window_size, wire_welcome_next, wire_welcome_parse_xul,
    wire_welcome_set_default_engine, wire_welcome_skip, wire_welcome_text_container,
};
pub(super) use widget::{
    wire_widget_attach_library, wire_widget_badge_download, wire_widget_cancel_download,
    wire_widget_detach_library, wire_widget_downloads_list_wrapper, wire_widget_file_name,
    wire_widget_foot_buttons, wire_widget_icon_url, wire_widget_is_from_little_window,
    wire_widget_is_private, wire_widget_join_status, wire_widget_on_created,
    wire_widget_on_destroyed, wire_widget_on_download_added, wire_widget_on_download_batch_ended,
    wire_widget_on_download_batch_starting, wire_widget_on_download_changed,
    wire_widget_on_download_removed, wire_widget_opens_when_done, wire_widget_parse,
    wire_widget_preview_url, wire_widget_schedule_close, wire_widget_toggle_open_when_done,
    wire_widget_update_badge_showing, wire_widget_window,
};
pub(super) use window_drag_child::{
    wire_window_drag_is_selectable_text, wire_window_drag_screen_point,
};
pub(super) use window_drag_parent::wire_window_drag_parent_is_snapped;
pub(super) use window_sync::{
    wire_window_sync_add_sync_handler, wire_window_sync_browser_windows_list,
    wire_window_sync_delegate_generic_sync_event, wire_window_sync_enqueue_swap,
    wire_window_sync_first_synced_window, wire_window_sync_get_active_tab_from_other_windows,
    wire_window_sync_get_item_from_window, wire_window_sync_get_tab_entries_from_cache,
    wire_window_sync_handle_next_event_internal, wire_window_sync_init, wire_window_sync_log,
    wire_window_sync_maybe_flush_tab_state, wire_window_sync_maybe_sync_attribute_change,
    wire_window_sync_new_tab_sync_id, wire_window_sync_on_tab_added_to_essentials,
    wire_window_sync_on_tab_group_moved, wire_window_sync_on_tab_group_update,
    wire_window_sync_on_tab_move, wire_window_sync_on_tab_removed_from_essentials,
    wire_window_sync_on_tab_ungrouped, wire_window_sync_on_zen_tab_icon_changed,
    wire_window_sync_on_zen_tab_label_changed,
    wire_window_sync_propagate_workspaces_to_all_windows, wire_window_sync_remove_sync_handler,
    wire_window_sync_run_on_all_windows, wire_window_sync_run_on_all_windows_async,
    wire_window_sync_set_pinned_initial_state, wire_window_sync_set_pinned_url,
    wire_window_sync_sync_item_for_all_windows, wire_window_sync_sync_tab_subtitle,
    wire_window_sync_uninit, wire_window_sync_with_tab_swap_in_flight,
};

pub(super) use zen_drag_and_drop::{
    wire_zen_drag_and_drop_clear_drag_over_visuals,
    wire_zen_drag_and_drop_clear_space_switch_timer,
    wire_zen_drag_and_drop_count_essential_columns, wire_zen_drag_and_drop_get_drag_image_offset,
    wire_zen_drag_and_drop_greatest_overlap, wire_zen_drag_and_drop_handle_window_drag_enter,
    wire_zen_drag_and_drop_is_essentials_promo, wire_zen_drag_and_drop_is_moving_tab,
    wire_zen_drag_and_drop_is_tab, wire_zen_drag_and_drop_is_tab_group_label,
    wire_zen_drag_and_drop_land_drag_image, wire_zen_drag_and_drop_make_drag_image_non_essential,
    wire_zen_drag_and_drop_move_together_selected_tabs, wire_zen_drag_and_drop_place_of,
    wire_zen_drag_and_drop_split_drop_ready,
};

pub(super) use zen_folder::{
    wire_zen_folder_active_groups, wire_zen_folder_add_tabs, wire_zen_folder_all_items,
    wire_zen_folder_all_items_recursive, wire_zen_folder_child_active_groups,
    wire_zen_folder_connected_callback, wire_zen_folder_create_subfolder, wire_zen_folder_group,
    wire_zen_folder_icon, wire_zen_folder_icon_url, wire_zen_folder_is_zen_folder,
    wire_zen_folder_on_click, wire_zen_folder_pinned, wire_zen_folder_rename,
    wire_zen_folder_reset_button, wire_zen_folder_root_most_collapsed_folder,
    wire_zen_folder_set_pinned, wire_zen_folder_unload_all_active_tabs,
    wire_zen_folder_unload_all_tabs, wire_zen_folder_unpack_tabs,
};

pub(super) use zen_kbs::{
    wire_zen_kbs_add_keys, wire_zen_kbs_apply_default_conflicts, wire_zen_kbs_binding_from,
    wire_zen_kbs_binding_from_attributes, wire_zen_kbs_binding_from_legacy,
    wire_zen_kbs_conflicts_enabled, wire_zen_kbs_default_binding_of, wire_zen_kbs_get_conflict,
    wire_zen_kbs_get_default_conflict, wire_zen_kbs_get_shortcut, wire_zen_kbs_legacy_file_path,
    wire_zen_kbs_normalize_modifiers, wire_zen_kbs_same_binding, wire_zen_kbs_set_conflict,
};
pub(super) use zen_mods::{
    wire_zen_mods_compare_versions, wire_zen_mods_compose_mod_api_url, wire_zen_mods_disable_mod,
    wire_zen_mods_enable_mod, wire_zen_mods_get_stylesheet_path_for_mod,
    wire_zen_mods_handle_disable_mods, wire_zen_mods_is_mod_installed,
    wire_zen_mods_mods_data_file, wire_zen_mods_mods_root_path, wire_zen_mods_sanitize_mod_name,
    wire_zen_mods_style_sheet_path, wire_zen_mods_update_mods, wire_zen_mods_update_pref,
};
pub(super) use zen_settings::{
    wire_zen_settings_build_mods_list, wire_zen_settings_check_for_theme_updates,
    wire_zen_settings_check_for_update_click, wire_zen_settings_disable_mod,
    wire_zen_settings_enable_mod, wire_zen_settings_export_themes, wire_zen_settings_import_themes,
    wire_zen_settings_init, wire_zen_settings_init_disable_all,
    wire_zen_settings_init_import_export, wire_zen_settings_mods_list, wire_zen_settings_observe,
    wire_zen_settings_promise, wire_zen_settings_remove_mod,
    wire_zen_settings_trigger_build_update_without_rebuild,
};

pub(super) use zen_live_folders::{
    wire_zen_live_folders_adopt_synced_folder, wire_zen_live_folders_apply_default_state_values,
    wire_zen_live_folders_delete_folder, wire_zen_live_folders_get_folder,
    wire_zen_live_folders_get_syncable_folder_data, wire_zen_live_folders_handle_event,
    wire_zen_live_folders_make_composite_id, wire_zen_live_folders_observe,
    wire_zen_live_folders_on_action_button_click, wire_zen_live_folders_on_command,
    wire_zen_live_folders_on_tab_group_removed, wire_zen_live_folders_read_state_from_disk,
    wire_zen_live_folders_save_state, wire_zen_live_folders_store_path,
    wire_zen_live_folders_write_state_to_disk,
};

pub(super) use zap_bar::{
    wire_zap_bar_close_find_bar, wire_zap_bar_on_hover, wire_zap_bar_on_unhover,
    wire_zap_bar_render, wire_zap_bar_send, wire_zap_bar_will_update,
};
pub(super) use zap_dissolve::{
    wire_zap_dissolve_animated_position, wire_zap_dissolve_bind_parameters,
    wire_zap_dissolve_compile_shader, wire_zap_dissolve_create_program, wire_zap_dissolve_dissolve,
    wire_zap_dissolve_draw, wire_zap_dissolve_get_element_by_id, wire_zap_dissolve_get_image_data,
    wire_zap_dissolve_hash1, wire_zap_dissolve_hash2, wire_zap_dissolve_hash3,
    wire_zap_dissolve_initialize, wire_zap_dissolve_initialize_elements, wire_zap_dissolve_mix1,
    wire_zap_dissolve_particle_pixel_pos, wire_zap_dissolve_request_draw,
    wire_zap_dissolve_reset_for_next_run, wire_zap_dissolve_resize_canvas_to_client_size,
    wire_zap_dissolve_rotate2_d, wire_zap_dissolve_set_uniform1f, wire_zap_dissolve_tear_down,
    wire_zap_dissolve_to_ndc,
};
pub(super) use zap_overlay::{
    wire_zap_overlay_cancel_zap, wire_zap_overlay_end_zap_preview,
    wire_zap_overlay_get_next_dissolve_effect, wire_zap_overlay_handle_event,
    wire_zap_overlay_handle_select_component_select, wire_zap_overlay_initialize,
    wire_zap_overlay_mode, wire_zap_overlay_on_zap_update, wire_zap_overlay_preview_zap,
    wire_zap_overlay_tear_down, wire_zap_overlay_unzap, wire_zap_overlay_update_zap_list,
};

pub(super) use super::{FieldFinal, TraceSpec, Verdict, WorkspaceFact};

use serde_json::Value;

/// The result comparison — None on equality, the delta string
/// otherwise (the JSON values compare structurally).
fn compare_result(expected: &Value, actual: Value) -> Option<String> {
    if actual == *expected {
        None
    } else {
        Some(format!("result: expected {expected} got {actual}"))
    }
}

/// The seam-read comparison — None on equality (or when the
/// scenario does not carry the reads observable), the delta
/// string otherwise.
fn compare_reads(expected: Option<&Vec<u64>>, actual: &[u64]) -> Option<String> {
    match expected {
        None => None,
        Some(exp) if exp == actual => None,
        Some(exp) => Some(format!("reads: expected {exp:?} got {actual:?}")),
    }
}

/// The leg-sequence comparison — None on equality (or when the
/// scenario does not carry the legs observable), the delta string
/// otherwise (the route-form family observable — INTEGRATION-42).
fn compare_legs(expected: Option<&Vec<String>>, actual: &[String]) -> Option<String> {
    match expected {
        None => None,
        Some(exp) if exp == actual => None,
        Some(exp) => Some(format!("legs: expected {exp:?} got {actual:?}")),
    }
}

/// The removal-pair comparison — None on equality (or when the
/// scenario does not carry the pairs observable), the delta
/// string otherwise.
fn compare_pairs(
    expected: Option<&Vec<(u64, String)>>,
    actual: &[(u64, String)],
) -> Option<String> {
    match expected {
        None => None,
        Some(exp) if exp == actual => None,
        Some(exp) => Some(format!("pairs: expected {exp:?} got {actual:?}")),
    }
}

/// The attribute-set comparison — None on equality (or when the
/// scenario does not carry the sets observable), the delta
/// string otherwise.
fn compare_sets(
    expected: Option<&Vec<(u64, String, String)>>,
    actual: &[(u64, String, String)],
) -> Option<String> {
    match expected {
        None => None,
        Some(exp) if exp == actual => None,
        Some(exp) => Some(format!("sets: expected {exp:?} got {actual:?}")),
    }
}

/// The deltas joined into ONE divergence detail (None when BOTH
/// observables match — the empty parts are filtered, the join
/// never leads with a separator).
fn merge_details(parts: Vec<Option<String>>) -> Option<String> {
    let parts: Vec<String> = parts.into_iter().flatten().collect();
    if parts.is_empty() {
        None
    } else {
        Some(parts.join("; "))
    }
}

/// The detail-to-verdict collapse — None = MATCH; Some = the
/// RECORDED divergence (the engine never fails the run). The
/// wiring tails share this ONE shape.
fn verdict(detail: Option<String>) -> Verdict {
    match detail {
        None => Verdict::Match,
        Some(d) => Verdict::Divergence { detail: d },
    }
}

/// The f64-to-JSON normalization — integral floats take the
/// INTEGER lexical form: the browser records `JSON.stringify(1)`
/// as `1` (the JS never writes the `.0` tail), while serde_json
/// serializes `1.0_f64` as `1.0` — and serde_json's Value
/// equality is lexical (int-vs-float). The normalization aligns
/// the Rust serialization with the JS record — the JSON number
/// is the SAME number (the lexing is a serialization convention,
/// NOT a value difference). The NaN/Infinity legs stay
/// unrepresentable (the trace format carries no NaN — the
/// format_time precedent).
fn json_f64(x: f64) -> Value {
    if x.is_finite() && x.fract() == 0.0 && x.abs() <= 9.2e18 {
        Value::from(x as i64)
    } else {
        Value::from(x)
    }
}

/// The f64-array normalization (the json_f64 element-wise — the
/// blend/composite channel arrays).
fn json_f64_array(a: [f64; 3]) -> Value {
    Value::Array(a.map(json_f64).to_vec())
}
