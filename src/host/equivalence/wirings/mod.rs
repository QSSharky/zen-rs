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

// ================================================================
// The canonical trace-fact readers (the house f_* set)
// ================================================================
//
// ONE definition per reader — every wiring module imports the name
// it rides (the call sites keep the bare `f_str(call, "key")` shape;
// the module-private duplicates are gone). The expect boundary is
// the house domain: a missing or mis-typed fact is an authoring bug
// — the expect message names the fact, the backtrace names the
// key's call site (the lib discipline: expect-with-msg, never a
// bare panic).

/// The string-fact read (the call key → the owned String).
fn f_str(call: &Value, key: &str) -> String {
    call[key]
        .as_str()
        .expect("the trace carries the string fact")
        .to_string()
}

/// The string-fact read from a bare value (the nested-fact form —
/// the carrier already rode the parse).
fn f_str_raw(v: &Value) -> String {
    v.as_str()
        .expect("the trace carries the string fact")
        .to_string()
}

/// The bool-fact read.
fn f_bool(call: &Value, key: &str) -> bool {
    call[key]
        .as_bool()
        .expect("the trace carries the bool fact")
}

/// The u64-fact read (the handle domain).
fn f_u64(call: &Value, key: &str) -> u64 {
    call[key].as_u64().expect("the trace carries the u64 fact")
}

/// The i64-fact read.
fn f_i64(call: &Value, key: &str) -> i64 {
    call[key].as_i64().expect("the trace carries the i64 fact")
}

/// The f64-fact read.
fn f_f64(call: &Value, key: &str) -> f64 {
    call[key].as_f64().expect("the trace carries the f64 fact")
}

/// The f64-fact read from a bare value (the array-element form —
/// the carrier already rode the parse).
fn f_f64_raw(v: &Value) -> f64 {
    v.as_f64().expect("the trace carries the f64 fact")
}

/// The string-array read (the serde form — the element shapes ride
/// the deserializer).
fn f_str_array(call: &Value, key: &str) -> Vec<String> {
    serde_json::from_value(call[key].clone()).expect("the trace carries the string array")
}

/// The optional string read (null OR absent -> None).
fn f_opt_str(call: &Value, key: &str) -> Option<String> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_str()
                .expect("the trace carries the optional string")
                .to_string(),
        ),
    }
}

/// The optional u64 read (null OR absent -> None).
fn f_opt_u64(call: &Value, key: &str) -> Option<u64> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(v.as_u64().expect("the trace carries the optional u64")),
    }
}

/// The optional bool read (null OR absent -> None).
fn f_opt_bool(call: &Value, key: &str) -> Option<bool> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(v.as_bool().expect("the trace carries the optional bool")),
    }
}

/// The optional string-array read (null OR absent -> None; the
/// serde form for the element shapes).
fn f_opt_str_array(call: &Value, key: &str) -> Option<Vec<String>> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            serde_json::from_value(v.clone()).expect("the trace carries the optional string array"),
        ),
    }
}

// ================================================================
// The wiring registry (the dispatch — ONE match over the trace `port`
// field; the module paths ride the wirings tree directly — the
// re-export plumbing is gone)
// ================================================================

/// Run ONE spec through the wiring registry (the port field keys
/// the registry; an unwired port yields Unsupported).
#[must_use]
pub fn run_spec(spec: &TraceSpec) -> Verdict {
    match spec.port.as_str() {
        "normalize_group_items" => folders::wire_normalize(spec),
        "depth" => folders::wire_depth(spec),
        "is_inside_collapsed_subfolder" => folders::wire_is_inside(spec),
        "style_cleanup" => folders::wire_style_cleanup(spec),
        "can_drop_element" => folders::wire_can_drop(spec),
        "format_relative_time" => folders::wire_format_time(spec),
        "update_folder_icon" => folders::wire_update_folder_icon(spec),
        "luminance" => spaces::wire_luminance(spec),
        "contrast_ratio" => spaces::wire_contrast_ratio(spec),
        "blend_colors" => spaces::wire_blend_colors(spec),
        "composite_over_underlay" => spaces::wire_composite_over_underlay(spec),
        "to_linear" => spaces::wire_to_linear(spec),
        "to_gamma" => spaces::wire_to_gamma(spec),
        "srgb_to_linear" => spaces::wire_srgb_to_linear(spec),
        "linear_to_srgb" => spaces::wire_linear_to_srgb(spec),
        "rgb_to_oklab" => spaces::wire_rgb_to_oklab(spec),
        "oklab_to_rgb" => spaces::wire_oklab_to_rgb(spec),
        "resolve_system_accent_color" => spaces::wire_resolve_system_accent_color(spec),
        "get_native_accent_color" => spaces::wire_get_native_accent_color(spec),
        "hsb_to_rgb" => spaces::wire_hsb_to_rgb(spec),
        "hex_to_rgb" => spaces::wire_hex_to_rgb(spec),
        "color_to_rgb" => spaces::wire_color_to_rgb(spec),
        "is_mica" => spaces::wire_is_mica(spec),
        "media_query" => spaces::wire_media_query(spec),
        "invalidate" => spaces::wire_invalidate(spec),
        "editing_workspace_id" => spaces::wire_editing_workspace_id(spec),
        "workspace_being_edited" => spaces::wire_workspace_being_edited(spec),
        "invalidate_gradient_cache" => spaces::wire_invalidate_gradient_cache(spec),
        "recalculate_dots" => spaces::wire_recalculate_dots(spec),
        "handle_panel_open" => spaces::wire_handle_panel_open(spec),
        "handle_panel_close" => spaces::wire_handle_panel_close(spec),
        "open_theme_picker_for_workspace" => spaces::wire_open_theme_picker_for_workspace(spec),
        "is_dark_mode" => spaces::wire_is_dark_mode(spec),
        "color_harmonies" => spaces::wire_color_harmonies(spec),
        "theme_modifier_element_separation" => {
            theme_modifier::wire_theme_modifier_element_separation(spec)
        }
        "themed_colors" => spaces::wire_themed_colors(spec),
        "get_toolbar_modified_base_raw" => spaces::wire_toolbar_modified_base_raw(spec),
        "get_toolbar_modified_base" => spaces::wire_toolbar_modified_base(spec),
        "underlay" => spaces::wire_underlay(spec),
        "get_color_harmony_type" => spaces::wire_get_color_harmony_type(spec),
        "cycle_texture" => spaces::wire_cycle_texture(spec),
        "on_texture_handler_mouse_down" => spaces::wire_on_texture_handler_mouse_down(spec),
        "on_texture_mouse_move" => spaces::wire_on_texture_mouse_move(spec),
        "on_texture_mouse_up" => spaces::wire_on_texture_mouse_up(spec),
        "on_texture_wrapper_click" => spaces::wire_on_texture_wrapper_click(spec),
        "on_texture_wrapper_wheel" => spaces::wire_on_texture_wrapper_wheel(spec),
        "add_color_to_custom_list" => spaces::wire_add_color_to_custom_list(spec),
        "add_custom_color" => spaces::wire_add_custom_color(spec),
        "reset_custom_color_list" => spaces::wire_reset_custom_color_list(spec),
        "handle_dark_mode_change" => spaces::wire_handle_dark_mode_change(spec),
        "should_be_dark_mode" => spaces::wire_should_be_dark_mode(spec),
        "browser_background_element" => spaces::wire_browser_background_element(spec),
        "toolbar_background_element" => spaces::wire_toolbar_background_element(spec),
        "calculate_initial_position" => spaces::wire_calculate_initial_position(spec),
        "get_color_from_position" => spaces::wire_get_color_from_position(spec),
        "gradient_signature" => spaces::wire_gradient_signature(spec),
        "get_gradient_for_workspace" => spaces::wire_get_gradient_for_workspace(spec),
        "get_accent_color_for_ui" => spaces::wire_get_accent_color_for_ui(spec),
        "can_be_transparent" => spaces::wire_can_be_transparent(spec),
        "is_translucent" => spaces::wire_is_translucent(spec),
        "layer_intensity" => spaces::wire_layer_intensity(spec),
        "layer_alpha" => spaces::wire_layer_alpha(spec),
        "translucent_layer_alpha" => spaces::wire_translucent_layer_alpha(spec),
        "window_alpha" => spaces::wire_window_alpha(spec),
        "composite_exact" => spaces::wire_composite_exact(spec),
        "mix_in_linear" => spaces::wire_mix_in_linear(spec),
        "mix_in_oklab" => spaces::wire_mix_in_oklab(spec),
        "mix_base" => spaces::wire_mix_base(spec),
        "base_mix_at" => spaces::wire_base_mix_at(spec),
        "solve_overlay_stop" => spaces::wire_solve_overlay_stop(spec),
        "paint" => spaces::wire_paint(spec),
        "paint_alpha" => spaces::wire_paint_alpha(spec),
        "color_stop" => spaces::wire_color_stop(spec),
        "painted_stop" => spaces::wire_painted_stop(spec),
        "overlay_layers" => spaces::wire_overlay_layers(spec),
        "get_jsonpos" => spaces::wire_get_jsonpos(spec),
        "get_angle_from_position" => spaces::wire_get_angle_from_position(spec),
        "get_distance_from_center" => spaces::wire_get_distance_from_center(spec),
        "wrap" => spaces::wire_wrap(spec),
        "parse_sine_path" => spaces::wire_parse_sine_path(spec),
        "interpolate_wave_path" => spaces::wire_interpolate_wave_path(spec),
        "get_theme" => spaces::wire_get_theme(spec),
        "fix_theme" => spaces::wire_fix_theme(spec),
        "get_primary_color" => spaces::wire_get_primary_color(spec),
        "get_most_dominant_color" => spaces::wire_get_most_dominant_color(spec),
        "get_single_rgbcolor" => spaces::wire_get_single_rgbcolor(spec),
        "title_colors" => spaces::wire_title_colors(spec),
        "toolbar_text_styles" => spaces::wire_toolbar_text_styles(spec),
        "get_browser_bg" => spaces::wire_get_browser_bg(spec),
        "boosts_on_search_changed" => library_sections::wire_boosts_on_search_changed(spec),
        "space_routing_on_search_changed" => {
            library_sections::wire_space_routing_on_search_changed(spec)
        }
        "media_on_filters_changed" => library_sections::wire_media_on_filters_changed(spec),
        "downloads_on_download_changed" => {
            library_sections::wire_downloads_on_download_changed(spec)
        }
        "downloads_on_search_changed" => library_sections::wire_downloads_on_search_changed(spec),
        "downloads_on_filters_changed" => library_sections::wire_downloads_on_filters_changed(spec),
        "downloads_on_download_batch_ended" => {
            library_sections::wire_downloads_on_download_batch_ended(spec)
        }
        "downloads_schedule_update" => library_sections::wire_downloads_schedule_update(spec),
        "downloads_render_subtitle" => library_sections::wire_downloads_render_subtitle(spec),
        "downloads_render_progress_ring" => {
            library_sections::wire_downloads_render_progress_ring(spec)
        }
        "downloads_render_cancel_button" => {
            library_sections::wire_downloads_render_cancel_button(spec)
        }
        "downloads_render_show_button" => library_sections::wire_downloads_render_show_button(spec),
        "history_on_search_changed" => library_sections::wire_history_on_search_changed(spec),
        "history_reset_and_fetch" => library_sections::wire_history_reset_and_fetch(spec),
        "history_render_visits" => library_sections::wire_history_render_visits(spec),
        "history_render_group_header" => library_sections::wire_history_render_group_header(spec),
        "history_render_empty" => library_sections::wire_history_render_empty(spec),
        "history_render_items" => library_sections::wire_history_render_items(spec),
        "history_count_visits" => library_sections::wire_history_count_visits(spec),
        "history_without_closed_id" => library_sections::wire_history_without_closed_id(spec),
        "history_without_url" => library_sections::wire_history_without_url(spec),
        "history_active_days_old" => library_sections::wire_history_active_days_old(spec),
        "history_active_sort" => library_sections::wire_history_active_sort(spec),
        "history_showing_closed" => library_sections::wire_history_showing_closed(spec),
        "history_filter_title_l10n_id" => library_sections::wire_history_filter_title_l10n_id(spec),
        "history_search_placeholder_l10n_id" => {
            library_sections::wire_history_search_placeholder_l10n_id(spec)
        }
        "history_format_url" => library_sections::wire_history_format_url(spec),
        "history_visit_key" => library_sections::wire_history_visit_key(spec),
        "history_on_list_scrolled_to_end" => {
            library_sections::wire_history_on_list_scrolled_to_end(spec)
        }
        "history_format_day" => library_sections::wire_history_format_day(spec),
        "history_tabs_by_day" => library_sections::wire_history_tabs_by_day(spec),
        "boosts_search_placeholder_l10n_id" => {
            library_sections::wire_boosts_search_placeholder_l10n_id(spec)
        }
        "boosts_boost_key" => library_sections::wire_boosts_boost_key(spec),
        "boosts_on_row_click" => library_sections::wire_boosts_on_row_click(spec),
        "space_routing_search_placeholder_l10n_id" => {
            library_sections::wire_space_routing_search_placeholder_l10n_id(spec)
        }
        "space_routing_space" => library_sections::wire_space_routing_space(spec),
        "space_routing_space_name" => library_sections::wire_space_routing_space_name(spec),
        "space_routing_start_new_route" => {
            library_sections::wire_space_routing_start_new_route(spec)
        }
        "space_routing_edit_route" => library_sections::wire_space_routing_edit_route(spec),
        "space_routing_cancel_draft_timer" => {
            library_sections::wire_space_routing_cancel_draft_timer(spec)
        }
        "space_routing_on_escape" => library_sections::wire_space_routing_on_escape(spec),
        "space_routing_close_form" => library_sections::wire_space_routing_close_form(spec),
        "space_routing_remove_route" => library_sections::wire_space_routing_remove_route(spec),
        "space_routing_set_default_external" => {
            library_sections::wire_space_routing_set_default_external(spec)
        }
        "space_routing_draft_is_valid" => library_sections::wire_space_routing_draft_is_valid(spec),
        "space_routing_save_draft" => library_sections::wire_space_routing_save_draft(spec),
        "media_search_placeholder_l10n_id" => {
            library_sections::wire_media_search_placeholder_l10n_id(spec)
        }
        "media_filter_title_l10n_id" => library_sections::wire_media_filter_title_l10n_id(spec),
        "media_kind_for" => library_sections::wire_media_kind_for(spec),
        "media_render" => library_sections::wire_media_render(spec),
        "media_filter_groups" => library_sections::wire_media_filter_groups(spec),
        "media_enabled" => library_sections::wire_media_enabled(spec),
        "media_enable" => library_sections::wire_media_enable(spec),
        "media_shown" => library_sections::wire_media_shown(spec),
        "media_render_items" => library_sections::wire_media_render_items(spec),
        "media_preview_is_open" => library::wire_media_preview_is_open(spec),
        "media_preview_item" => library::wire_media_preview_item(spec),
        "media_preview_fade_out" => library::wire_media_preview_fade_out(spec),
        "media_preview_step" => library::wire_media_preview_step(spec),
        "media_preview_relative_date" => library::wire_media_preview_relative_date(spec),
        "downloads_search_placeholder_l10n_id" => {
            library_sections::wire_downloads_search_placeholder_l10n_id(spec)
        }
        "downloads_filter_title_l10n_id" => {
            library_sections::wire_downloads_filter_title_l10n_id(spec)
        }
        "downloads_has_file" => library_sections::wire_downloads_has_file(spec),
        "downloads_is_missing" => library_sections::wire_downloads_is_missing(spec),
        "downloads_is_pending" => library_sections::wire_downloads_is_pending(spec),
        "downloads_on_download_batch_starting" => {
            library_sections::wire_downloads_on_download_batch_starting(spec)
        }
        "downloads_tab_menu" => library_sections::wire_downloads_tab_menu(spec),
        "downloads_on_list_scrolled_to_end" => {
            library_sections::wire_downloads_on_list_scrolled_to_end(spec)
        }
        "downloads_file" => library_sections::wire_downloads_file(spec),
        "downloads_file_type" => library_sections::wire_downloads_file_type(spec),
        "downloads_active_types" => library_sections::wire_downloads_active_types(spec),
        "downloads_when_cutoff" => library_sections::wire_downloads_when_cutoff(spec),
        "downloads_join_status" => library_sections::wire_downloads_join_status(spec),
        "downloads_opens_when_done" => library_sections::wire_downloads_opens_when_done(spec),
        "downloads_show_in_folder" => library_sections::wire_downloads_show_in_folder(spec),
        "downloads_toggle_open_when_done" => {
            library_sections::wire_downloads_toggle_open_when_done(spec)
        }
        "downloads_cancel_download" => library_sections::wire_downloads_cancel_download(spec),
        "downloads_open_download" => library_sections::wire_downloads_open_download(spec),
        "downloads_delete_download_file" => {
            library_sections::wire_downloads_delete_download_file(spec)
        }
        "downloads_hide_download" => library_sections::wire_downloads_hide_download(spec),
        "downloads_is_action_enabled" => library_sections::wire_downloads_is_action_enabled(spec),
        "downloads_do_action" => library_sections::wire_downloads_do_action(spec),
        "downloads_copy_file" => library_sections::wire_downloads_copy_file(spec),
        "utils_is_library_copy" => library::wire_utils_is_library_copy(spec),
        "utils_download_string" => library::wire_utils_download_string(spec),
        "utils_is_blocked" => library::wire_utils_is_blocked(spec),
        "utils_extension_of" => library::wire_utils_extension_of(spec),
        "utils_content_type_of" => library::wire_utils_content_type_of(spec),
        "utils_media_kind_of" => library::wire_utils_media_kind_of(spec),
        "utils_file_group_of" => library::wire_utils_file_group_of(spec),
        "utils_can_draw_thumbnail" => library::wire_utils_can_draw_thumbnail(spec),
        "utils_blocked_text" => library::wire_utils_blocked_text(spec),
        "utils_join_download_status" => library::wire_utils_join_download_status(spec),
        "utils_can_retry" => library::wire_utils_can_retry(spec),
        "utils_speed_text" => library::wire_utils_speed_text(spec),
        "utils_transfer_text" => library::wire_utils_transfer_text(spec),
        "widget_window" => widget::wire_widget_window(spec),
        "widget_foot_buttons" => widget::wire_widget_foot_buttons(spec),
        "widget_is_private" => widget::wire_widget_is_private(spec),
        "widget_downloads_list_wrapper" => widget::wire_widget_downloads_list_wrapper(spec),
        "widget_parse" => widget::wire_widget_parse(spec),
        "widget_opens_when_done" => widget::wire_widget_opens_when_done(spec),
        "widget_join_status" => widget::wire_widget_join_status(spec),
        "widget_icon_url" => widget::wire_widget_icon_url(spec),
        "widget_file_name" => widget::wire_widget_file_name(spec),
        "widget_badge_download" => widget::wire_widget_badge_download(spec),
        "widget_schedule_close" => widget::wire_widget_schedule_close(spec),
        "widget_on_download_batch_starting" => widget::wire_widget_on_download_batch_starting(spec),
        "widget_on_created" => widget::wire_widget_on_created(spec),
        "widget_on_destroyed" => widget::wire_widget_on_destroyed(spec),
        "widget_attach_library" => widget::wire_widget_attach_library(spec),
        "widget_detach_library" => widget::wire_widget_detach_library(spec),
        "widget_on_download_changed" => widget::wire_widget_on_download_changed(spec),
        "widget_on_download_removed" => widget::wire_widget_on_download_removed(spec),
        "widget_on_download_added" => widget::wire_widget_on_download_added(spec),
        "widget_update_badge_showing" => widget::wire_widget_update_badge_showing(spec),
        "widget_toggle_open_when_done" => widget::wire_widget_toggle_open_when_done(spec),
        "widget_preview_url" => widget::wire_widget_preview_url(spec),
        "widget_is_from_little_window" => widget::wire_widget_is_from_little_window(spec),
        "widget_cancel_download" => widget::wire_widget_cancel_download(spec),
        "widget_on_download_batch_ended" => widget::wire_widget_on_download_batch_ended(spec),
        "search_when_filter_group" => search::wire_search_when_filter_group(spec),
        "search_placeholder_l10n_id" => search::wire_search_placeholder_l10n_id(spec),
        "search_filter_title_l10n_id" => search::wire_search_filter_title_l10n_id(spec),
        "search_filter_groups" => search::wire_search_filter_groups(spec),
        "search_render_items" => search::wire_search_render_items(spec),
        "search_on_search_changed" => search::wire_search_on_search_changed(spec),
        "search_on_filters_changed" => search::wire_search_on_filters_changed(spec),
        "search_on_list_scrolled_to_end" => search::wire_search_on_list_scrolled_to_end(spec),
        "search_is_filter_active" => search::wire_search_is_filter_active(spec),
        "search_active_when_days" => search::wire_search_active_when_days(spec),
        "search_toggle_filter" => search::wire_search_toggle_filter(spec),
        "search_render_filter_option" => search::wire_search_render_filter_option(spec),
        "search_render_top_button" => search::wire_search_render_top_button(spec),
        "search_render_panel" => search::wire_search_render_panel(spec),
        "search_render_footer" => search::wire_search_render_footer(spec),
        "zen_library_active_section" => library::wire_zen_library_active_section(spec),
        "zen_library_active_tab" => library::wire_zen_library_active_tab(spec),
        "zen_library_library_progress" => library::wire_zen_library_library_progress(spec),
        "zen_library_library_on_right" => library::wire_zen_library_library_on_right(spec),
        "zen_library_open_progress" => library::wire_zen_library_open_progress(spec),
        "zen_library_has_adopted_buttons" => library::wire_zen_library_has_adopted_buttons(spec),
        "zen_library_create_render_root" => library::wire_zen_library_create_render_root(spec),
        "zen_library_is_library_open" => library::wire_zen_library_is_library_open(spec),
        "zen_library_is_library_slightly_open" => {
            library::wire_zen_library_is_library_slightly_open(spec)
        }
        "zen_library_hidden_tabs" => library::wire_zen_library_hidden_tabs(spec),
        "zen_library_rail_sections" => library::wire_zen_library_rail_sections(spec),
        "zen_library_toggle_customizing" => library::wire_zen_library_toggle_customizing(spec),
        "zen_library_is_hidden" => library::wire_zen_library_is_hidden(spec),
        "zen_library_is_compact_mode" => library::wire_zen_library_is_compact_mode(spec),
        "zen_library_covers_window_buttons" => {
            library::wire_zen_library_covers_window_buttons(spec)
        }
        "zen_library_animate" => library::wire_zen_library_animate(spec),
        "zen_library_close" => library::wire_zen_library_close(spec),
        "zen_library_ready_swipe" => library::wire_zen_library_ready_swipe(spec),
        "zen_library_swipe_animation_end" => library::wire_zen_library_swipe_animation_end(spec),
        "zen_library_focus_active_section" => library::wire_zen_library_focus_active_section(spec),
        "zen_library_on_tab_open" => library::wire_zen_library_on_tab_open(spec),
        "zen_library_keep_open_while" => library::wire_zen_library_keep_open_while(spec),
        "zen_library_first_updated" => library::wire_zen_library_first_updated(spec),
        "library_ops_restore_window_buttons" => {
            library::wire_library_ops_restore_window_buttons(spec)
        }
        "library_ops_stop_swipe" => library::wire_library_ops_stop_swipe(spec),
        "library_ops_tell_section" => library::wire_library_ops_tell_section(spec),
        "library_ops_update_mounted_sections" => {
            library::wire_library_ops_update_mounted_sections(spec)
        }
        "toggle_tab_hidden" => library::wire_toggle_tab_hidden(spec),
        "lazy_getter_app_content" => library::wire_lazy_getter_app_content(spec),
        "lazy_getter_toast_container" => library::wire_lazy_getter_toast_container(spec),
        "spaces_section_on_shown" => library_sections::wire_spaces_section_on_shown(spec),
        "spaces_section_real_element_for" => {
            library_sections::wire_spaces_section_real_element_for(spec)
        }
        "spaces_section_refresh_strips_now" => {
            library_sections::wire_spaces_section_refresh_strips_now(spec)
        }
        "spaces_section_on_plus_button_click" => {
            library_sections::wire_spaces_section_on_plus_button_click(spec)
        }
        "spaces_section_on_hidden" => library_sections::wire_spaces_section_on_hidden(spec),
        "spaces_section_on_library_opening" => {
            library_sections::wire_spaces_section_on_library_opening(spec)
        }
        "spaces_section_active_cards" => library_sections::wire_spaces_section_active_cards(spec),
        "spaces_section_cards" => library_sections::wire_spaces_section_cards(spec),
        "spaces_section_refresh_strips" => {
            library_sections::wire_spaces_section_refresh_strips(spec)
        }
        "spaces_section_space_of" => library_sections::wire_spaces_section_space_of(spec),
        "spaces_section_rename_ids" => library_sections::wire_spaces_section_rename_ids(spec),
        "spaces_section_open_theme_picker" => {
            library_sections::wire_spaces_section_open_theme_picker(spec)
        }
        "spaces_section_open_actions" => library_sections::wire_spaces_section_open_actions(spec),
        "spaces_section_list" => library_sections::wire_spaces_section_list(spec),
        "spaces_section_connected_callback" => {
            library_sections::wire_spaces_section_connected_callback(spec)
        }
        "spaces_section_disconnected_callback" => {
            library_sections::wire_spaces_section_disconnected_callback(spec)
        }
        "spaces_section_begin_tab_landing" => {
            library_sections::wire_spaces_section_begin_tab_landing(spec)
        }
        "spaces_section_copy_for_tab" => library_sections::wire_spaces_section_copy_for_tab(spec),
        "spaces_section_on_library_closing" => {
            library_sections::wire_spaces_section_on_library_closing(spec)
        }
        "spaces_section_on_rename_key_down" => {
            library_sections::wire_spaces_section_on_rename_key_down(spec)
        }
        "spaces_section_commit_rename" => library_sections::wire_spaces_section_commit_rename(spec),
        "spaces_section_on_pointer_move" => {
            library_sections::wire_spaces_section_on_pointer_move(spec)
        }
        "spaces_section_plus_button_width" => {
            library_sections::wire_spaces_section_plus_button_width(spec)
        }
        "spaces_section_cards_width" => library_sections::wire_spaces_section_cards_width(spec),
        "spaces_section_update_scroll_borders" => {
            library_sections::wire_spaces_section_update_scroll_borders(spec)
        }
        "spaces_section_updated" => library_sections::wire_spaces_section_updated(spec),
        "spaces_section_update_drag" => library_sections::wire_spaces_section_update_drag(spec),
        "spaces_section_on_pointer_down" => {
            library_sections::wire_spaces_section_on_pointer_down(spec)
        }
        "spaces_section_auto_scroll" => library_sections::wire_spaces_section_auto_scroll(spec),
        "spaces_section_shift_cards" => library_sections::wire_spaces_section_shift_cards(spec),
        "spaces_section_on_pointer_up" => library_sections::wire_spaces_section_on_pointer_up(spec),
        "spaces_section_update_library_width" => {
            library_sections::wire_spaces_section_update_library_width(spec)
        }
        "spaces_section_mark_resizing" => library_sections::wire_spaces_section_mark_resizing(spec),
        "spaces_section_done" => library_sections::wire_spaces_section_done(spec),
        "spaces_section_on_end" => library_sections::wire_spaces_section_on_end(spec),
        "spaces_section_fill_groups" => library_sections::wire_spaces_section_fill_groups(spec),
        "spaces_section_row_positions" => library_sections::wire_spaces_section_row_positions(spec),
        "spaces_section_animate_rows" => library_sections::wire_spaces_section_animate_rows(spec),
        "spaces_section_copy_folder_icon" => {
            library_sections::wire_spaces_section_copy_folder_icon(spec)
        }
        "drag_and_drop_target_for_drop" => library::wire_drag_and_drop_target_for_drop(spec),
        "drag_and_drop_landing_supported" => library::wire_drag_and_drop_landing_supported(spec),
        "add_swipe_ease_in_out" => spaces::wire_add_swipe_ease_in_out(spec),
        "add_swipe_tabs_on_right" => spaces::wire_add_swipe_tabs_on_right(spec),
        "add_swipe_progress" => spaces::wire_add_swipe_progress(spec),
        "add_swipe_library_on_right" => spaces::wire_add_swipe_library_on_right(spec),
        "add_swipe_rubber_band" => spaces::wire_add_swipe_rubber_band(spec),
        "add_swipe_swipe_reset" => spaces::wire_add_swipe_swipe_reset(spec),
        "add_swipe_start_swipe" => spaces::wire_add_swipe_start_swipe(spec),
        "add_swipe_end_swipe" => spaces::wire_add_swipe_end_swipe(spec),
        "add_swipe_swipe_progress" => spaces::wire_add_swipe_swipe_progress(spec),
        "add_swipe_on_swipe_animation_end" => spaces::wire_add_swipe_on_swipe_animation_end(spec),
        "add_swipe_after_swipe_action" => spaces::wire_add_swipe_after_swipe_action(spec),
        "add_swipe_destroy_element" => spaces::wire_add_swipe_destroy_element(spec),
        "manager_getters_tabbox_children" => spaces::wire_manager_getters_tabbox_children(spec),
        "manager_getters_tabbox_children_without_empty" => {
            spaces::wire_manager_getters_tabbox_children_without_empty(spec)
        }
        "manager_getters_should_animate_essentials" => {
            spaces::wire_manager_getters_should_animate_essentials(spec)
        }
        "manager_getters_space_container_id" => {
            spaces::wire_manager_getters_space_container_id(spec)
        }
        "manager_getters_get_current_space_container_id" => {
            spaces::wire_manager_getters_get_current_space_container_id(spec)
        }
        "manager_getters_get_current_essentials_container" => {
            spaces::wire_manager_getters_get_current_essentials_container(spec)
        }
        "manager_getters_private_window_or_disabled" => {
            spaces::wire_manager_getters_private_window_or_disabled(spec)
        }
        "manager_getters_is_changing_workspace" => {
            spaces::wire_manager_getters_is_changing_workspace(spec)
        }
        "manager_getters_current_window_is_syncing" => {
            spaces::wire_manager_getters_current_window_is_syncing(spec)
        }
        "manager_getters_workspace_enabled" => spaces::wire_manager_getters_workspace_enabled(spec),
        "manager_getters_pinned_tabs_container" => {
            spaces::wire_manager_getters_pinned_tabs_container(spec)
        }
        "manager_getters_workspace_element" => spaces::wire_manager_getters_workspace_element(spec),
        "manager_getters_can_collect_session_restore_fragments" => {
            spaces::wire_manager_getters_can_collect_session_restore_fragments(spec)
        }
        "manager_getters_begin_session_restore_fragments" => {
            spaces::wire_manager_getters_begin_session_restore_fragments(spec)
        }
        "manager_getters_get_session_restore_fragment" => {
            spaces::wire_manager_getters_get_session_restore_fragment(spec)
        }
        "manager_getters_session_restore_container" => {
            spaces::wire_manager_getters_session_restore_container(spec)
        }
        "manager_getters_session_restore_anchor" => {
            spaces::wire_manager_getters_session_restore_anchor(spec)
        }
        "manager_getters_get_folder_root" => spaces::wire_manager_getters_get_folder_root(spec),
        "manager_getters_initialize_workspace_navigation" => {
            spaces::wire_manager_getters_initialize_workspace_navigation(spec)
        }
        "manager_getters_hovering_sidebar" => spaces::wire_manager_getters_hovering_sidebar(spec),
        "manager_getters_observer_function" => spaces::wire_manager_getters_observer_function(spec),
        "manager_getters_log" => spaces::wire_manager_getters_log(spec),
        "manager_getters_initialize_empty_tab" => {
            spaces::wire_manager_getters_initialize_empty_tab(spec)
        }
        "manager_getters_get_workspace_from_id" => {
            spaces::wire_manager_getters_get_workspace_from_id(spec)
        }
        "manager_getters_resolve_workspace_from_clistring" => {
            spaces::wire_manager_getters_resolve_workspace_from_clistring(spec)
        }
        "manager_getters_get_workspaces" => spaces::wire_manager_getters_get_workspaces(spec),
        "manager_getters_get_workspaces_for_session_store" => {
            spaces::wire_manager_getters_get_workspaces_for_session_store(spec)
        }
        "manager_getters_is_workspace_active" => {
            spaces::wire_manager_getters_is_workspace_active(spec)
        }
        "manager_getters_get_active_workspace" => {
            spaces::wire_manager_getters_get_active_workspace(spec)
        }
        "manager_getters_workspace_has_icon" => {
            spaces::wire_manager_getters_workspace_has_icon(spec)
        }
        "manager_getters_get_workspace_icon" => {
            spaces::wire_manager_getters_get_workspace_icon(spec)
        }
        "manager_getters_should_show_containers" => {
            spaces::wire_manager_getters_should_show_containers(spec)
        }
        "manager_getters_is_private_window" => spaces::wire_manager_getters_is_private_window(spec),
        "manager_getters_should_close_window" => {
            spaces::wire_manager_getters_should_close_window(spec)
        }
        "manager_getters_finish_switch_animations" => {
            spaces::wire_manager_getters_finish_switch_animations(spec)
        }
        "manager_getters_cancel_swipe_animation" => {
            spaces::wire_manager_getters_cancel_swipe_animation(spec)
        }
        "manager_getters_change_workspace_with_id" => {
            spaces::wire_manager_getters_change_workspace_with_id(spec)
        }
        "manager_getters_settle_adopted_tabs" => {
            spaces::wire_manager_getters_settle_adopted_tabs(spec)
        }
        "manager_getters_move_tab_to_workspace" => {
            spaces::wire_manager_getters_move_tab_to_workspace(spec)
        }
        "manager_getters_should_change_to_tab" => {
            spaces::wire_manager_getters_should_change_to_tab(spec)
        }
        "manager_getters_set_animating_background" => {
            spaces::wire_manager_getters_set_animating_background(spec)
        }
        "manager_getters_fix_ctrl_tab_behavior" => {
            spaces::wire_manager_getters_fix_ctrl_tab_behavior(spec)
        }
        "manager_getters_handle_tab_before_remove" => {
            spaces::wire_manager_getters_handle_tab_before_remove(spec)
        }
        "manager_getters_change_to_empty_tab" => {
            spaces::wire_manager_getters_change_to_empty_tab(spec)
        }
        "manager_getters_find_tab_to_blur" => spaces::wire_manager_getters_find_tab_to_blur(spec),
        "manager_getters_pinned_tab_count" => spaces::wire_manager_getters_pinned_tab_count(spec),
        "manager_getters_update_all_tabs_containers" => {
            spaces::wire_manager_getters_update_all_tabs_containers(spec)
        }
        "manager_getters_fix_indicators_names" => {
            spaces::wire_manager_getters_fix_indicators_names(spec)
        }
        "manager_getters_all_pinned_containers" => {
            spaces::wire_manager_getters_all_pinned_containers(spec)
        }
        "manager_getters_delete_workspace_owned_tabs" => {
            spaces::wire_manager_getters_delete_workspace_owned_tabs(spec)
        }
        "manager_getters_unload_workspace" => spaces::wire_manager_getters_unload_workspace(spec),
        "manager_getters_unload_all_other_workspaces" => {
            spaces::wire_manager_getters_unload_all_other_workspaces(spec)
        }
        "manager_getters_save_workspace" => spaces::wire_manager_getters_save_workspace(spec),
        "manager_getters_create_workspace_element" => {
            spaces::wire_manager_getters_create_workspace_element(spec)
        }
        "manager_getters_create_workspace_tabs_section" => {
            spaces::wire_manager_getters_create_workspace_tabs_section(spec)
        }
        "manager_getters_handle_initial_tab" => {
            spaces::wire_manager_getters_handle_initial_tab(spec)
        }
        "manager_getters_should_show_tab" => spaces::wire_manager_getters_should_show_tab(spec),
        "manager_getters_should_show_tab_in_current_workspace" => {
            spaces::wire_manager_getters_should_show_tab_in_current_workspace(spec)
        }
        "manager_getters_tabs_in_containers" => {
            spaces::wire_manager_getters_tabs_in_containers(spec)
        }
        "manager_getters_unpinned_tabs_in_workspace" => {
            spaces::wire_manager_getters_unpinned_tabs_in_workspace(spec)
        }
        "manager_getters_change_workspace" => spaces::wire_manager_getters_change_workspace(spec),
        "manager_getters_change_workspace_from_command_line" => {
            spaces::wire_manager_getters_change_workspace_from_command_line(spec)
        }
        "manager_getters_change_workspace_shortcut" => {
            spaces::wire_manager_getters_change_workspace_shortcut(spec)
        }
        "manager_getters_shortcut_switch_to" => {
            spaces::wire_manager_getters_shortcut_switch_to(spec)
        }
        "manager_getters_switch_if_needed" => spaces::wire_manager_getters_switch_if_needed(spec),
        "manager_getters_fix_tab_positions" => spaces::wire_manager_getters_fix_tab_positions(spec),
        "manager_getters_recurse_folder" => spaces::wire_manager_getters_recurse_folder(spec),
        "manager_getters_on_before_tab_select" => {
            spaces::wire_manager_getters_on_before_tab_select(spec)
        }
        "manager_getters_all_used_browsers" => spaces::wire_manager_getters_all_used_browsers(spec),
        "manager_getters_context_share_workspace" => {
            spaces::wire_manager_getters_context_share_workspace(spec)
        }
        "manager_getters_get_context_id_if_needed" => {
            spaces::wire_manager_getters_get_context_id_if_needed(spec)
        }
        "manager_getters_reorder_workspace" => spaces::wire_manager_getters_reorder_workspace(spec),
        "manager_getters_reorganize_tabs_after_welcome" => {
            spaces::wire_manager_getters_reorganize_tabs_after_welcome(spec)
        }
        "manager_getters_is_bookmark_in_another_workspace" => {
            spaces::wire_manager_getters_is_bookmark_in_another_workspace(spec)
        }
        "manager_getters_initialize_workspace_bookmarks" => {
            spaces::wire_manager_getters_initialize_workspace_bookmarks(spec)
        }
        "manager_getters_prepare_new_workspace" => {
            spaces::wire_manager_getters_prepare_new_workspace(spec)
        }
        "manager_easing_ease_out_cubic" => glance::wire_manager_easing_ease_out_cubic(spec),
        "manager_easing_spring_ease" => glance::wire_manager_easing_spring_ease(spec),
        "manager_spring_calculate_distance" => glance::wire_manager_spring_calculate_distance(spec),
        "manager_spring_opening_spring" => glance::wire_manager_spring_opening_spring(spec),
        "manager_spring_opening_visual_duration" => {
            glance::wire_manager_spring_opening_visual_duration(spec)
        }
        "manager_spring_sample_at" => glance::wire_manager_spring_sample_at(spec),
        "manager_spring_settling" => glance::wire_manager_spring_settling(spec),
        "manager_spring_soften_settle" => glance::wire_manager_spring_soften_settle(spec),
        "manager_accessors_detached_browser" => {
            glance::wire_manager_accessors_detached_browser(spec)
        }
        "manager_accessors_current_browser" => glance::wire_manager_accessors_current_browser(spec),
        "manager_accessors_current_tab" => glance::wire_manager_accessors_current_tab(spec),
        "manager_accessors_current_parent_tab" => {
            glance::wire_manager_accessors_current_parent_tab(spec)
        }
        "manager_accessors_handle_main_command_set" => {
            glance::wire_manager_accessors_handle_main_command_set(spec)
        }
        "manager_accessors_get_focused_tab" => glance::wire_manager_accessors_get_focused_tab(spec),
        "manager_accessors_get_tab_or_glance_child" => {
            glance::wire_manager_accessors_get_tab_or_glance_child(spec)
        }
        "manager_accessors_last_link_click_data" => {
            glance::wire_manager_accessors_last_link_click_data(spec)
        }
        "manager_accessors_store_original_position" => {
            glance::wire_manager_accessors_store_original_position(spec)
        }
        "manager_accessors_can_close_glance" => {
            glance::wire_manager_accessors_can_close_glance(spec)
        }
        "manager_accessors_check_permit_unload" => {
            glance::wire_manager_accessors_check_permit_unload(spec)
        }
        "manager_accessors_clear_container_styles" => {
            glance::wire_manager_accessors_clear_container_styles(spec)
        }
        "manager_accessors_remove_parent_background" => {
            glance::wire_manager_accessors_remove_parent_background(spec)
        }
        "manager_accessors_is_valid_glance_url" => {
            glance::wire_manager_accessors_is_valid_glance_url(spec)
        }
        "manager_accessors_is_glance_enabled_for_search" => {
            glance::wire_manager_accessors_is_glance_enabled_for_search(spec)
        }
        "manager_lifecycle_init" => glance::wire_manager_lifecycle_init(spec),
        "manager_lifecycle_on_overlay_click" => {
            glance::wire_manager_lifecycle_on_overlay_click(spec)
        }
        "manager_lifecycle_observe" => glance::wire_manager_lifecycle_observe(spec),
        "manager_lifecycle_register_glance" => glance::wire_manager_lifecycle_register_glance(spec),
        "manager_lifecycle_set_animation_state" => {
            glance::wire_manager_lifecycle_set_animation_state(spec)
        }
        "manager_lifecycle_on_fullscreen_entered" => {
            glance::wire_manager_lifecycle_on_fullscreen_entered(spec)
        }
        "manager_lifecycle_on_tab_close" => glance::wire_manager_lifecycle_on_tab_close(spec),
        "manager_lifecycle_prepare_glance_for_closing" => {
            glance::wire_manager_lifecycle_prepare_glance_for_closing(spec)
        }
        "manager_lifecycle_reset_glance_state" => {
            glance::wire_manager_lifecycle_reset_glance_state(spec)
        }
        "manager_lifecycle_set_glance_states" => {
            glance::wire_manager_lifecycle_set_glance_states(spec)
        }
        "manager_lifecycle_fill_overlay" => glance::wire_manager_lifecycle_fill_overlay(spec),
        "manager_lifecycle_handle_zen_folder_pinning" => {
            glance::wire_manager_lifecycle_handle_zen_folder_pinning(spec)
        }
        "manager_lifecycle_handle_zen_folder_pinning_for_split" => {
            glance::wire_manager_lifecycle_handle_zen_folder_pinning_for_split(spec)
        }
        "manager_lifecycle_prepare_tab_for_full_open" => {
            glance::wire_manager_lifecycle_prepare_tab_for_full_open(spec)
        }
        "manager_lifecycle_setup_observers" => glance::wire_manager_lifecycle_setup_observers(spec),
        "manager_lifecycle_configure_glance_elements" => {
            glance::wire_manager_lifecycle_configure_glance_elements(spec)
        }
        "manager_lifecycle_configure_new_tab" => {
            glance::wire_manager_lifecycle_configure_new_tab(spec)
        }
        "manager_lifecycle_finish_opening_glance" => {
            glance::wire_manager_lifecycle_finish_opening_glance(spec)
        }
        "manager_lifecycle_open_glance_for_tab" => {
            glance::wire_manager_lifecycle_open_glance_for_tab(spec)
        }
        "manager_lifecycle_setup_preferences" => {
            glance::wire_manager_lifecycle_setup_preferences(spec)
        }
        "manager_lifecycle_add_element_preview" => {
            glance::wire_manager_lifecycle_add_element_preview(spec)
        }
        "manager_lifecycle_create_glance_preview_element" => {
            glance::wire_manager_lifecycle_create_glance_preview_element(spec)
        }
        "manager_lifecycle_create_new_overlay_buttons" => {
            glance::wire_manager_lifecycle_create_new_overlay_buttons(spec)
        }
        "manager_lifecycle_create_tab_options" => {
            glance::wire_manager_lifecycle_create_tab_options(spec)
        }
        "manager_lifecycle_handle_element_preview" => {
            glance::wire_manager_lifecycle_handle_element_preview(spec)
        }
        "manager_lifecycle_is_glance_load_allowed" => {
            glance::wire_manager_lifecycle_is_glance_load_allowed(spec)
        }
        "manager_lifecycle_on_unload" => glance::wire_manager_lifecycle_on_unload(spec),
        "manager_lifecycle_prepare_glance_animation" => {
            glance::wire_manager_lifecycle_prepare_glance_animation(spec)
        }
        "manager_lifecycle_setup_event_listeners" => {
            glance::wire_manager_lifecycle_setup_event_listeners(spec)
        }
        "manager_lifecycle_setup_glance_positioning" => {
            glance::wire_manager_lifecycle_setup_glance_positioning(spec)
        }
        "manager_lifecycle_delete_glance" => glance::wire_manager_lifecycle_delete_glance(spec),
        "manager_lifecycle_image_bitmap_to_object_url" => {
            glance::wire_manager_lifecycle_image_bitmap_to_object_url(spec)
        }
        "manager_lifecycle_on_location_change_open_glance" => {
            glance::wire_manager_lifecycle_on_location_change_open_glance(spec)
        }
        "manager_lifecycle_quick_open_glance" => {
            glance::wire_manager_lifecycle_quick_open_glance(spec)
        }
        "manager_lifecycle_should_open_tab_in_glance" => {
            glance::wire_manager_lifecycle_should_open_tab_in_glance(spec)
        }
        "manager_lifecycle_create_detached_host" => {
            glance::wire_manager_lifecycle_create_detached_host(spec)
        }
        "manager_lifecycle_create_browser_element" => {
            glance::wire_manager_lifecycle_create_browser_element(spec)
        }
        "manager_lifecycle_animate_sidebar_buttons" => {
            glance::wire_manager_lifecycle_animate_sidebar_buttons(spec)
        }
        "manager_lifecycle_create_closing_data_from_original_position" => {
            glance::wire_manager_lifecycle_create_closing_data_from_original_position(spec)
        }
        "manager_lifecycle_is_activation_key_pressed" => {
            glance::wire_manager_lifecycle_is_activation_key_pressed(spec)
        }
        "manager_lifecycle_insert_into_context_menu" => {
            glance::wire_manager_lifecycle_insert_into_context_menu(spec)
        }
        "manager_lifecycle_finalize_glance_opening" => {
            glance::wire_manager_lifecycle_finalize_glance_opening(spec)
        }
        "manager_lifecycle_handle_confirmation_timeout" => {
            glance::wire_manager_lifecycle_handle_confirmation_timeout(spec)
        }
        "manager_lifecycle_open_glance_for_bookmark" => {
            glance::wire_manager_lifecycle_open_glance_for_bookmark(spec)
        }
        "manager_lifecycle_create_glance_data_from_bookmark" => {
            glance::wire_manager_lifecycle_create_glance_data_from_bookmark(spec)
        }
        "manager_lifecycle_animate_glance_closing" => {
            glance::wire_manager_lifecycle_animate_glance_closing(spec)
        }
        "manager_lifecycle_animate_overlay_buttons" => {
            glance::wire_manager_lifecycle_animate_overlay_buttons(spec)
        }
        "manager_lifecycle_animate_parent_background" => {
            glance::wire_manager_lifecycle_animate_parent_background(spec)
        }
        "manager_lifecycle_animate_parent_background_close" => {
            glance::wire_manager_lifecycle_animate_parent_background_close(spec)
        }
        "manager_lifecycle_animate_full_open" => {
            glance::wire_manager_lifecycle_animate_full_open(spec)
        }
        "manager_lifecycle_manage_tab_close" => {
            glance::wire_manager_lifecycle_manage_tab_close(spec)
        }
        "manager_lifecycle_quick_close_glance" => {
            glance::wire_manager_lifecycle_quick_close_glance(spec)
        }
        "manager_lifecycle_tab_domains_differ" => {
            glance::wire_manager_lifecycle_tab_domains_differ(spec)
        }
        "manager_lifecycle_animate_glance_opening" => {
            glance::wire_manager_lifecycle_animate_glance_opening(spec)
        }
        "manager_lifecycle_get_element_preview_data" => {
            glance::wire_manager_lifecycle_get_element_preview_data(spec)
        }
        "manager_lifecycle_finalize_glance_closing" => {
            glance::wire_manager_lifecycle_finalize_glance_closing(spec)
        }
        "manager_lifecycle_reset_glance_states" => {
            glance::wire_manager_lifecycle_reset_glance_states(spec)
        }
        "manager_lifecycle_split_glance" => glance::wire_manager_lifecycle_split_glance(spec),
        "manager_lifecycle_open_glance_for_search" => {
            glance::wire_manager_lifecycle_open_glance_for_search(spec)
        }
        "manager_lifecycle_close_glance" => glance::wire_manager_lifecycle_close_glance(spec),
        "sync_model_canonical_json" => sync::wire_sync_model_canonical_json(spec),
        "sync_model_record_digest" => sync::wire_sync_model_record_digest(spec),
        "sync_model_sorted_clone" => sync::wire_sync_model_sorted_clone(spec),
        "sync_model_syncable_icon_url" => sync::wire_sync_model_syncable_icon_url(spec),
        "sync_model_applied_stamp_now" => sync::wire_sync_model_applied_stamp_now(spec),
        "sync_model_current_stamp" => sync::wire_sync_model_current_stamp(spec),
        "sync_model_sidebar_ready" => sync::wire_sync_model_sidebar_ready(spec),
        "sync_model_sync_log" => sync::wire_sync_model_sync_log(spec),
        "sync_model_builtin_id_for_guid" => sync::wire_sync_model_builtin_id_for_guid(spec),
        "sync_model_is_tab_record_material" => sync::wire_sync_model_is_tab_record_material(spec),
        "sync_model_is_syncable_tab" => sync::wire_sync_model_is_syncable_tab(spec),
        "sync_model_tab_identity" => sync::wire_sync_model_tab_identity(spec),
        "sync_model_digest_all" => sync::wire_sync_model_digest_all(spec),
        "sync_model_get_all_record_ids" => sync::wire_sync_model_get_all_record_ids(spec),
        "sync_model_item_exists" => sync::wire_sync_model_item_exists(spec),
        "sync_model_project_record" => sync::wire_sync_model_project_record(spec),
        "sync_model_guid_for_context_id" => sync::wire_sync_model_guid_for_context_id(spec),
        "sync_model_context_id_for_guid" => sync::wire_sync_model_context_id_for_guid(spec),
        "sync_model_ensure_builtin_container" => {
            sync::wire_sync_model_ensure_builtin_container(spec)
        }
        "sync_model_register_container_guid" => sync::wire_sync_model_register_container_guid(spec),
        "sync_model_forget_container_guid" => sync::wire_sync_model_forget_container_guid(spec),
        "sync_model_compute_changed_ids" => sync::wire_sync_model_compute_changed_ids(spec),
        "sync_model_has_pending_changes" => sync::wire_sync_model_has_pending_changes(spec),
        "sync_model_note_applied" => sync::wire_sync_model_note_applied(spec),
        "sync_model_projection_context" => sync::wire_sync_model_projection_context(spec),
        "sync_model_folder_of" => sync::wire_sync_model_folder_of(spec),
        "sync_model_projections" => sync::wire_sync_model_projections(spec),
        "sync_ops_version" => sync_ops::wire_sync_ops_version(spec),
        "sync_ops_sync_priority" => sync_ops::wire_sync_ops_sync_priority(spec),
        "sync_ops_allow_skipped_record" => sync_ops::wire_sync_ops_allow_skipped_record(spec),
        "sync_ops_store_obj" => sync_ops::wire_sync_ops_store_obj(spec),
        "sync_ops_tracker_obj" => sync_ops::wire_sync_ops_tracker_obj(spec),
        "sync_ops_record_obj" => sync_ops::wire_sync_ops_record_obj(spec),
        "sync_ops_ignore_all" => sync_ops::wire_sync_ops_ignore_all(spec),
        "sync_ops_set_ignore_all" => sync_ops::wire_sync_ops_set_ignore_all(spec),
        "sync_ops_change_item_id" => sync_ops::wire_sync_ops_change_item_id(spec),
        "sync_ops_track_remaining_changes" => sync_ops::wire_sync_ops_track_remaining_changes(spec),
        "sync_ops_reconcile" => sync_ops::wire_sync_ops_reconcile(spec),
        "sync_ops_get_changed_ids" => sync_ops::wire_sync_ops_get_changed_ids(spec),
        "sync_ops_on_records_written" => sync_ops::wire_sync_ops_on_records_written(spec),
        "sync_ops_observe" => sync_ops::wire_sync_ops_observe(spec),
        "sync_applier_resolve_container_id" => {
            sync_applier::wire_sync_applier_resolve_container_id(spec)
        }
        "sync_applier_apply_batch" => sync_applier::wire_sync_applier_apply_batch(spec),
        "sync_applier_apply_relative_order" => {
            sync_applier::wire_sync_applier_apply_relative_order(spec)
        }
        "sync_applier_apply_ordering" => sync_applier::wire_sync_applier_apply_ordering(spec),
        "boosts_editor_common_fonts" => boosts_editor::wire_boosts_editor_common_fonts(spec),
        "boosts_editor_resolve_font_slot" => {
            boosts_editor::wire_boosts_editor_resolve_font_slot(spec)
        }
        "boosts_editor_to_xy" => boosts_editor::wire_boosts_editor_to_xy(spec),
        "boosts_editor_update_dot" => boosts_editor::wire_boosts_editor_update_dot(spec),
        "boosts_editor_update_circle_radius" => {
            boosts_editor::wire_boosts_editor_update_circle_radius(spec)
        }
        "boosts_editor_set_secondary_dot_pos" => {
            boosts_editor::wire_boosts_editor_set_secondary_dot_pos(spec)
        }
        "boosts_editor_update_arc_fill" => boosts_editor::wire_boosts_editor_update_arc_fill(spec),
        "boosts_editor_set_dot_pos" => boosts_editor::wire_boosts_editor_set_dot_pos(spec),
        "boosts_editor_shuffle_boost" => boosts_editor::wire_boosts_editor_shuffle_boost(spec),
        "boosts_editor_reset_boost" => boosts_editor::wire_boosts_editor_reset_boost(spec),
        "boosts_editor_is_dark_mode" => boosts_editor::wire_boosts_editor_is_dark_mode(spec),
        "boosts_editor_linked_browser" => boosts_editor::wire_boosts_editor_linked_browser(spec),
        "boosts_editor_zen_boosts_parent" => {
            boosts_editor::wire_boosts_editor_zen_boosts_parent(spec)
        }
        "boosts_editor_on_inspector_button_pressed" => {
            boosts_editor::wire_boosts_editor_on_inspector_button_pressed(spec)
        }
        "boosts_editor_on_close_pressed" => {
            boosts_editor::wire_boosts_editor_on_close_pressed(spec)
        }
        "boosts_editor_on_picker_button_pressed" => {
            boosts_editor::wire_boosts_editor_on_picker_button_pressed(spec)
        }
        "boosts_editor_on_zap_button_pressed" => {
            boosts_editor::wire_boosts_editor_on_zap_button_pressed(spec)
        }
        "boosts_editor_on_focus_button_pressed" => {
            boosts_editor::wire_boosts_editor_on_focus_button_pressed(spec)
        }
        "boosts_editor_kill_other_editor_instances" => {
            boosts_editor::wire_boosts_editor_kill_other_editor_instances(spec)
        }
        "boosts_editor_disable_all_pickers" => {
            boosts_editor::wire_boosts_editor_disable_all_pickers(spec)
        }
        "boosts_editor_add_picker_observer" => {
            boosts_editor::wire_boosts_editor_add_picker_observer(spec)
        }
        "boosts_editor_remove_picker_observer" => {
            boosts_editor::wire_boosts_editor_remove_picker_observer(spec)
        }
        "boosts_editor_on_update_code_button_visual" => {
            boosts_editor::wire_boosts_editor_on_update_code_button_visual(spec)
        }
        "boosts_editor_on_update_picker_button_visual" => {
            boosts_editor::wire_boosts_editor_on_update_picker_button_visual(spec)
        }
        "boosts_editor_open_advanced_color_options" => {
            boosts_editor::wire_boosts_editor_open_advanced_color_options(spec)
        }
        "boosts_editor_insert_code" => boosts_editor::wire_boosts_editor_insert_code(spec),
        "boosts_editor_append_code" => boosts_editor::wire_boosts_editor_append_code(spec),
        "boosts_editor_on_code_editor_change" => {
            boosts_editor::wire_boosts_editor_on_code_editor_change(spec)
        }
        "boosts_editor_on_share_boost_pressed" => {
            boosts_editor::wire_boosts_editor_on_share_boost_pressed(spec)
        }
        "boosts_editor_on_picker_picked_callback" => {
            boosts_editor::wire_boosts_editor_on_picker_picked_callback(spec)
        }
        "boosts_editor_on_update_picker_observer" => {
            boosts_editor::wire_boosts_editor_on_update_picker_observer(spec)
        }
        "boosts_editor_on_update_zap_value" => {
            boosts_editor::wire_boosts_editor_on_update_zap_value(spec)
        }
        "boosts_editor_on_boost_case_pressed" => {
            boosts_editor::wire_boosts_editor_on_boost_case_pressed(spec)
        }
        "boosts_editor_on_toggle_disable" => {
            boosts_editor::wire_boosts_editor_on_toggle_disable(spec)
        }
        "boosts_editor_on_toggle_invert" => {
            boosts_editor::wire_boosts_editor_on_toggle_invert(spec)
        }
        "boosts_editor_update_current_boost" => {
            boosts_editor::wire_boosts_editor_update_current_boost(spec)
        }
        "boosts_editor_delete_boost" => boosts_editor::wire_boosts_editor_delete_boost(spec),
        "boosts_editor_on_save_boost_click" => {
            boosts_editor::wire_boosts_editor_on_save_boost_click(spec)
        }
        "boosts_editor_on_load_boost_click" => {
            boosts_editor::wire_boosts_editor_on_load_boost_click(spec)
        }
        "boosts_editor_handle_close" => boosts_editor::wire_boosts_editor_handle_close(spec),
        "boosts_editor_load_boost" => boosts_editor::wire_boosts_editor_load_boost(spec),
        "boosts_editor_save_boost" => boosts_editor::wire_boosts_editor_save_boost(spec),
        "boosts_editor_update_color_scheme" => {
            boosts_editor::wire_boosts_editor_update_color_scheme(spec)
        }
        "boosts_editor_on_update_zap_button_visual" => {
            boosts_editor::wire_boosts_editor_on_update_zap_button_visual(spec)
        }
        "boosts_editor_init_color_picker" => {
            boosts_editor::wire_boosts_editor_init_color_picker(spec)
        }
        "boosts_editor_uninit_color_picker" => {
            boosts_editor::wire_boosts_editor_uninit_color_picker(spec)
        }
        "boosts_editor_on_mouse_move" => boosts_editor::wire_boosts_editor_on_mouse_move(spec),
        "boosts_editor_on_mouse_down" => boosts_editor::wire_boosts_editor_on_mouse_down(spec),
        "boosts_editor_on_mouse_up" => boosts_editor::wire_boosts_editor_on_mouse_up(spec),
        "boosts_editor_on_boost_size_pressed" => {
            boosts_editor::wire_boosts_editor_on_boost_size_pressed(spec)
        }
        "boosts_editor_on_color_option_change" => {
            boosts_editor::wire_boosts_editor_on_color_option_change(spec)
        }
        "boosts_editor_on_theme_picker_click" => {
            boosts_editor::wire_boosts_editor_on_theme_picker_click(spec)
        }
        "boosts_editor_init_arc_svg" => boosts_editor::wire_boosts_editor_init_arc_svg(spec),
        "boosts_editor_update_case_button_visuals" => {
            boosts_editor::wire_boosts_editor_update_case_button_visuals(spec)
        }
        "boosts_editor_update_size_button_visuals" => {
            boosts_editor::wire_boosts_editor_update_size_button_visuals(spec)
        }
        "boosts_editor_update_button_toggle_visuals" => {
            boosts_editor::wire_boosts_editor_update_button_toggle_visuals(spec)
        }
        "boosts_editor_update_color_control_slider_visuals" => {
            boosts_editor::wire_boosts_editor_update_color_control_slider_visuals(spec)
        }
        "boosts_editor_update_all_visuals" => {
            boosts_editor::wire_boosts_editor_update_all_visuals(spec)
        }
        "boosts_editor_uninit" => boosts_editor::wire_boosts_editor_uninit(spec),
        "boosts_editor_observe" => boosts_editor::wire_boosts_editor_observe(spec),
        "boosts_editor_init_fonts" => boosts_editor::wire_boosts_editor_init_fonts(spec),
        "boosts_editor_fetch_font_list" => boosts_editor::wire_boosts_editor_fetch_font_list(spec),
        "boosts_editor_on_code_button_pressed" => {
            boosts_editor::wire_boosts_editor_on_code_button_pressed(spec)
        }
        "boosts_editor_on_code_back_button_pressed" => {
            boosts_editor::wire_boosts_editor_on_code_back_button_pressed(spec)
        }
        "boosts_editor_on_font_button_click" => {
            boosts_editor::wire_boosts_editor_on_font_button_click(spec)
        }
        "boosts_editor_on_font_dropdown_select" => {
            boosts_editor::wire_boosts_editor_on_font_dropdown_select(spec)
        }
        "boosts_editor_on_font_change" => boosts_editor::wire_boosts_editor_on_font_change(spec),
        "boosts_editor_update_font_button_visuals" => {
            boosts_editor::wire_boosts_editor_update_font_button_visuals(spec)
        }
        "boosts_editor_window_import_animation" => {
            boosts_editor::wire_boosts_editor_window_import_animation(spec)
        }
        "boosts_manager_add_zap_selector_to_active" => {
            boosts_manager::wire_boosts_manager_add_zap_selector_to_active(spec)
        }
        "boosts_manager_apply_size_override" => {
            boosts_manager::wire_boosts_manager_apply_size_override(spec)
        }
        "boosts_manager_are_tabs_on_right_side" => {
            boosts_manager::wire_boosts_manager_are_tabs_on_right_side(spec)
        }
        "boosts_manager_boost_data_from_shared" => {
            boosts_manager::wire_boosts_manager_boost_data_from_shared(spec)
        }
        "boosts_manager_can_boost_site" => boosts_manager::wire_boosts_manager_can_boost_site(spec),
        "boosts_manager_clear_zap_selectors_for_active" => {
            boosts_manager::wire_boosts_manager_clear_zap_selectors_for_active(spec)
        }
        "boosts_manager_create_domain_entry" => {
            boosts_manager::wire_boosts_manager_create_domain_entry(spec)
        }
        "boosts_manager_create_new_boost" => {
            boosts_manager::wire_boosts_manager_create_new_boost(spec)
        }
        "boosts_manager_css_path" => boosts_manager::wire_boosts_manager_css_path(spec),
        "boosts_manager_delete_domain_entry" => {
            boosts_manager::wire_boosts_manager_delete_domain_entry(spec)
        }
        "boosts_manager_get_active_boost_id" => {
            boosts_manager::wire_boosts_manager_get_active_boost_id(spec)
        }
        "boosts_manager_get_domain_entry" => {
            boosts_manager::wire_boosts_manager_get_domain_entry(spec)
        }
        "boosts_manager_get_empty_boost_entry" => {
            boosts_manager::wire_boosts_manager_get_empty_boost_entry(spec)
        }
        "boosts_manager_get_or_create_domain_entry" => {
            boosts_manager::wire_boosts_manager_get_or_create_domain_entry(spec)
        }
        "boosts_manager_is_safe_shared_selector" => {
            boosts_manager::wire_boosts_manager_is_safe_shared_selector(spec)
        }
        "boosts_manager_is_valid_shared_domain" => {
            boosts_manager::wire_boosts_manager_is_valid_shared_domain(spec)
        }
        "boosts_manager_load_active_boost_from_store" => {
            boosts_manager::wire_boosts_manager_load_active_boost_from_store(spec)
        }
        "boosts_manager_load_boost_from_store" => {
            boosts_manager::wire_boosts_manager_load_boost_from_store(spec)
        }
        "boosts_manager_load_boosts_from_store" => {
            boosts_manager::wire_boosts_manager_load_boosts_from_store(spec)
        }
        "boosts_manager_make_boost_active_for_domain" => {
            boosts_manager::wire_boosts_manager_make_boost_active_for_domain(spec)
        }
        "boosts_manager_notify" => boosts_manager::wire_boosts_manager_notify(spec),
        "boosts_manager_observe" => boosts_manager::wire_boosts_manager_observe(spec),
        "boosts_manager_read_boost_css" => boosts_manager::wire_boosts_manager_read_boost_css(spec),
        "boosts_manager_read_boosts_from_store" => {
            boosts_manager::wire_boosts_manager_read_boosts_from_store(spec)
        }
        "boosts_manager_receive_boost" => boosts_manager::wire_boosts_manager_receive_boost(spec),
        "boosts_manager_registered_boost_for_domain" => {
            boosts_manager::wire_boosts_manager_registered_boost_for_domain(spec)
        }
        "boosts_manager_remove_zap_selector_to_active" => {
            boosts_manager::wire_boosts_manager_remove_zap_selector_to_active(spec)
        }
        "boosts_manager_sanitize_shared_css" => {
            boosts_manager::wire_boosts_manager_sanitize_shared_css(spec)
        }
        "boosts_manager_save_boost_to_store" => {
            boosts_manager::wire_boosts_manager_save_boost_to_store(spec)
        }
        "boosts_manager_selectors_for_mode" => {
            boosts_manager::wire_boosts_manager_selectors_for_mode(spec)
        }
        "boosts_manager_share_boost" => boosts_manager::wire_boosts_manager_share_boost(spec),
        "boosts_manager_store_path" => boosts_manager::wire_boosts_manager_store_path(spec),
        "boosts_manager_sync_all_boosts_to_backend" => {
            boosts_manager::wire_boosts_manager_sync_all_boosts_to_backend(spec)
        }
        "boosts_manager_sync_boost_to_backend" => {
            boosts_manager::wire_boosts_manager_sync_boost_to_backend(spec)
        }
        "boosts_manager_sync_workspace_accents" => {
            boosts_manager::wire_boosts_manager_sync_workspace_accents(spec)
        }
        "boosts_manager_toggle_boost_active_for_domain" => {
            boosts_manager::wire_boosts_manager_toggle_boost_active_for_domain(spec)
        }
        "boosts_manager_update_boost" => boosts_manager::wire_boosts_manager_update_boost(spec),
        "boosts_manager_update_boost_size_override" => {
            boosts_manager::wire_boosts_manager_update_boost_size_override(spec)
        }
        "boosts_manager_write_boost_css" => {
            boosts_manager::wire_boosts_manager_write_boost_css(spec)
        }
        "boosts_manager_write_to_disk" => boosts_manager::wire_boosts_manager_write_to_disk(spec),
        "child_ops_add_event_listeners" => child_ops::wire_child_ops_add_event_listeners(spec),
        "child_ops_add_zap_selector" => child_ops::wire_child_ops_add_zap_selector(spec),
        "child_ops_clear_zap_selectors" => child_ops::wire_child_ops_clear_zap_selectors(spec),
        "child_ops_did_destroy" => child_ops::wire_child_ops_did_destroy(spec),
        "child_ops_disable_picker_mode" => child_ops::wire_child_ops_disable_picker_mode(spec),
        "child_ops_disable_zap_mode" => child_ops::wire_child_ops_disable_zap_mode(spec),
        "child_ops_get_zap_selectors" => child_ops::wire_child_ops_get_zap_selectors(spec),
        "child_ops_handle_zap_bar_message" => {
            child_ops::wire_child_ops_handle_zap_bar_message(spec)
        }
        "child_ops_handle_zap_event" => child_ops::wire_child_ops_handle_zap_event(spec),
        "child_ops_has_zap_entries" => child_ops::wire_child_ops_has_zap_entries(spec),
        "child_ops_host_without_port" => child_ops::wire_child_ops_host_without_port(spec),
        "child_ops_is_zap_mode_enabled" => child_ops::wire_child_ops_is_zap_mode_enabled(spec),
        "child_ops_matching_focus_selectors" => {
            child_ops::wire_child_ops_matching_focus_selectors(spec)
        }
        "child_ops_on_picker_selection" => child_ops::wire_child_ops_on_picker_selection(spec),
        "child_ops_remove_event_listeners" => {
            child_ops::wire_child_ops_remove_event_listeners(spec)
        }
        "child_ops_remove_zap_selector" => child_ops::wire_child_ops_remove_zap_selector(spec),
        "child_ops_send_notify" => child_ops::wire_child_ops_send_notify(spec),
        "child_ops_send_to_zap_bar" => child_ops::wire_child_ops_send_to_zap_bar(spec),
        "child_ops_send_zap_bar_update" => child_ops::wire_child_ops_send_zap_bar_update(spec),
        "child_ops_start_picking_overlay" => child_ops::wire_child_ops_start_picking_overlay(spec),
        "child_ops_start_zapping_overlay" => child_ops::wire_child_ops_start_zapping_overlay(spec),
        "child_ops_temp_hide_zapped_element" => {
            child_ops::wire_child_ops_temp_hide_zapped_element(spec)
        }
        "child_ops_temp_show_zapped_element" => {
            child_ops::wire_child_ops_temp_show_zapped_element(spec)
        }
        "child_ops_toggle_zap_mode" => child_ops::wire_child_ops_toggle_zap_mode(spec),
        "parent_ops_did_destroy" => parent_ops::wire_parent_ops_did_destroy(spec),
        "parent_ops_observe" => parent_ops::wire_parent_ops_observe(spec),
        "parent_ops_set_zap_bar_visible" => parent_ops::wire_parent_ops_set_zap_bar_visible(spec),
        "selector_ops_clamp" => selector_ops::wire_selector_ops_clamp(spec),
        "selector_ops_cancel_select" => selector_ops::wire_selector_ops_cancel_select(spec),
        "selector_ops_update_highlight" => selector_ops::wire_selector_ops_update_highlight(spec),
        "selector_ops_hide_hover_div" => selector_ops::wire_selector_ops_hide_hover_div(spec),
        "selector_ops_show_hover_div" => selector_ops::wire_selector_ops_show_hover_div(spec),
        "selector_ops_reset_hover_div" => selector_ops::wire_selector_ops_reset_hover_div(spec),
        "selector_ops_hide_selector_component" => {
            selector_ops::wire_selector_ops_hide_selector_component(spec)
        }
        "selector_ops_show_selector_component" => {
            selector_ops::wire_selector_ops_show_selector_component(spec)
        }
        "selector_ops_get_element_by_id" => selector_ops::wire_selector_ops_get_element_by_id(spec),
        "selector_ops_handle_page_change" => {
            selector_ops::wire_selector_ops_handle_page_change(spec)
        }
        "selector_ops_initialize" => selector_ops::wire_selector_ops_initialize(spec),
        "selector_ops_remove_highlight" => selector_ops::wire_selector_ops_remove_highlight(spec),
        "selector_ops_get_selection" => selector_ops::wire_selector_ops_get_selection(spec),
        "selector_ops_update_path_text_field" => {
            selector_ops::wire_selector_ops_update_path_text_field(spec)
        }
        "selector_ops_handle_select" => selector_ops::wire_selector_ops_handle_select(spec),
        "selector_ops_set_state" => selector_ops::wire_selector_ops_set_state(spec),
        "selector_ops_handle_click" => selector_ops::wire_selector_ops_handle_click(spec),
        "selector_ops_handle_mouse_move" => selector_ops::wire_selector_ops_handle_mouse_move(spec),
        "selector_ops_show_highlight" => selector_ops::wire_selector_ops_show_highlight(spec),
        "selector_ops_handle_event" => selector_ops::wire_selector_ops_handle_event(spec),
        "selector_ops_set_selector_component_position" => {
            selector_ops::wire_selector_ops_set_selector_component_position(spec)
        }
        "selector_ops_initialize_elements" => {
            selector_ops::wire_selector_ops_initialize_elements(spec)
        }
        "selector_ops_find_best_exact_selector" => {
            selector_ops::wire_selector_ops_find_best_exact_selector(spec)
        }
        "selector_ops_get_selection_path" => {
            selector_ops::wire_selector_ops_get_selection_path(spec)
        }
        "share_dialog_build_smooth_path" => share_dialog::wire_share_dialog_build_smooth_path(spec),
        "share_dialog_distance" => share_dialog::wire_share_dialog_distance(spec),
        "share_dialog_draw_signature" => share_dialog::wire_share_dialog_draw_signature(spec),
        "share_dialog_get_signature_length" => {
            share_dialog::wire_share_dialog_get_signature_length(spec)
        }
        "share_dialog_init_signature" => share_dialog::wire_share_dialog_init_signature(spec),
        "share_dialog_mouse_to_signature_coords" => {
            share_dialog::wire_share_dialog_mouse_to_signature_coords(spec)
        }
        "share_dialog_reset_signature" => share_dialog::wire_share_dialog_reset_signature(spec),
        "share_dialog_serialize_signature" => {
            share_dialog::wire_share_dialog_serialize_signature(spec)
        }
        "share_dialog_signature_mouse_down" => {
            share_dialog::wire_share_dialog_signature_mouse_down(spec)
        }
        "share_dialog_signature_mouse_move" => {
            share_dialog::wire_share_dialog_signature_mouse_move(spec)
        }
        "share_dialog_signature_mouse_up" => {
            share_dialog::wire_share_dialog_signature_mouse_up(spec)
        }
        "share_dialog_add_event_listener" => {
            share_dialog::wire_share_dialog_add_event_listener(spec)
        }
        "share_dialog_observe" => share_dialog::wire_share_dialog_observe(spec),
        "share_dialog_draw_screenshot" => share_dialog::wire_share_dialog_draw_screenshot(spec),
        "share_dialog_on_boost_info_button_pressed" => {
            share_dialog::wire_share_dialog_on_boost_info_button_pressed(spec)
        }
        "share_dialog_on_get_pressed" => share_dialog::wire_share_dialog_on_get_pressed(spec),
        "share_dialog_on_right_pane_button_click" => {
            share_dialog::wire_share_dialog_on_right_pane_button_click(spec)
        }
        "share_dialog_on_left_pane_button_click" => {
            share_dialog::wire_share_dialog_on_left_pane_button_click(spec)
        }
        "share_dialog_set_screenshot_hidden" => {
            share_dialog::wire_share_dialog_set_screenshot_hidden(spec)
        }
        "share_dialog_describe" => share_dialog::wire_share_dialog_describe(spec),
        "share_dialog_update_pane_button_style" => {
            share_dialog::wire_share_dialog_update_pane_button_style(spec)
        }
        "share_dialog_boost_data" => share_dialog::wire_share_dialog_boost_data(spec),
        "share_dialog_receive_init" => share_dialog::wire_share_dialog_receive_init(spec),
        "share_dialog_lifecycle_scale" => share_dialog::wire_share_dialog_lifecycle_scale(spec),
        "share_dialog_lifecycle_init" => share_dialog::wire_share_dialog_lifecycle_init(spec),
        "share_dialog_lifecycle_init_icon" => {
            share_dialog::wire_share_dialog_lifecycle_init_icon(spec)
        }
        "share_dialog_lifecycle_init_captured_site" => {
            share_dialog::wire_share_dialog_lifecycle_init_captured_site(spec)
        }
        "share_dialog_lifecycle_init_screenshot_framing" => {
            share_dialog::wire_share_dialog_lifecycle_init_screenshot_framing(spec)
        }
        "share_dialog_lifecycle_on_share_pressed" => {
            share_dialog::wire_share_dialog_lifecycle_on_share_pressed(spec)
        }
        "share_manager_split_group" => share_manager::wire_share_manager_split_group(spec),
        "share_manager_items" => share_manager::wire_share_manager_items(spec),
        "share_manager_folder" => share_manager::wire_share_manager_folder(spec),
        "share_manager_tab" => share_manager::wire_share_manager_tab(spec),
        "share_manager_icon" => share_manager::wire_share_manager_icon(spec),
        "share_manager_theme" => share_manager::wire_share_manager_theme(spec),
        "share_manager_gradient_color" => share_manager::wire_share_manager_gradient_color(spec),
        "share_manager_parse_css_color" => share_manager::wire_share_manager_parse_css_color(spec),
        "share_manager_enabled" => share_manager::wire_share_manager_enabled(spec),
        "share_manager_share_folder" => share_manager::wire_share_manager_share_folder(spec),
        "share_manager_share_split_view" => {
            share_manager::wire_share_manager_share_split_view(spec)
        }
        "share_manager_show_create_error" => {
            share_manager::wire_share_manager_show_create_error(spec)
        }
        "share_manager_ensure_styles" => share_manager::wire_share_manager_ensure_styles(spec),
        "share_manager_set_host_tab_subtitle" => {
            share_manager::wire_share_manager_set_host_tab_subtitle(spec)
        }
        "share_manager_clear_host_tab_subtitle" => {
            share_manager::wire_share_manager_clear_host_tab_subtitle(spec)
        }
        "share_manager_import_gradient_color" => {
            share_manager::wire_share_manager_import_gradient_color(spec)
        }
        "zen_drag_and_drop_is_tab" => zen_drag_and_drop::wire_zen_drag_and_drop_is_tab(spec),
        "zen_drag_and_drop_is_tab_group_label" => {
            zen_drag_and_drop::wire_zen_drag_and_drop_is_tab_group_label(spec)
        }
        "zen_drag_and_drop_is_essentials_promo" => {
            zen_drag_and_drop::wire_zen_drag_and_drop_is_essentials_promo(spec)
        }
        "zen_drag_and_drop_greatest_overlap" => {
            zen_drag_and_drop::wire_zen_drag_and_drop_greatest_overlap(spec)
        }
        "zen_drag_and_drop_is_moving_tab" => {
            zen_drag_and_drop::wire_zen_drag_and_drop_is_moving_tab(spec)
        }
        "zen_drag_and_drop_clear_space_switch_timer" => {
            zen_drag_and_drop::wire_zen_drag_and_drop_clear_space_switch_timer(spec)
        }
        "zen_drag_and_drop_split_drop_ready" => {
            zen_drag_and_drop::wire_zen_drag_and_drop_split_drop_ready(spec)
        }
        "zen_drag_and_drop_handle_window_drag_enter" => {
            zen_drag_and_drop::wire_zen_drag_and_drop_handle_window_drag_enter(spec)
        }
        "zen_drag_and_drop_place_of" => zen_drag_and_drop::wire_zen_drag_and_drop_place_of(spec),
        "zen_drag_and_drop_land_drag_image" => {
            zen_drag_and_drop::wire_zen_drag_and_drop_land_drag_image(spec)
        }
        "zen_drag_and_drop_clear_drag_over_visuals" => {
            zen_drag_and_drop::wire_zen_drag_and_drop_clear_drag_over_visuals(spec)
        }
        "zen_drag_and_drop_move_together_selected_tabs" => {
            zen_drag_and_drop::wire_zen_drag_and_drop_move_together_selected_tabs(spec)
        }
        "zen_drag_and_drop_get_drag_image_offset" => {
            zen_drag_and_drop::wire_zen_drag_and_drop_get_drag_image_offset(spec)
        }
        "zen_drag_and_drop_count_essential_columns" => {
            zen_drag_and_drop::wire_zen_drag_and_drop_count_essential_columns(spec)
        }
        "zen_drag_and_drop_make_drag_image_non_essential" => {
            zen_drag_and_drop::wire_zen_drag_and_drop_make_drag_image_non_essential(spec)
        }
        "zen_live_folders_get_folder" => zen_live_folders::wire_zen_live_folders_get_folder(spec),
        "zen_live_folders_make_composite_id" => {
            zen_live_folders::wire_zen_live_folders_make_composite_id(spec)
        }
        "zen_live_folders_store_path" => zen_live_folders::wire_zen_live_folders_store_path(spec),
        "zen_live_folders_apply_default_state_values" => {
            zen_live_folders::wire_zen_live_folders_apply_default_state_values(spec)
        }
        "zen_live_folders_write_state_to_disk" => {
            zen_live_folders::wire_zen_live_folders_write_state_to_disk(spec)
        }
        "zen_live_folders_read_state_from_disk" => {
            zen_live_folders::wire_zen_live_folders_read_state_from_disk(spec)
        }
        "zen_live_folders_handle_event" => {
            zen_live_folders::wire_zen_live_folders_handle_event(spec)
        }
        "zen_live_folders_on_command" => zen_live_folders::wire_zen_live_folders_on_command(spec),
        "zen_live_folders_delete_folder" => {
            zen_live_folders::wire_zen_live_folders_delete_folder(spec)
        }
        "zen_live_folders_save_state" => zen_live_folders::wire_zen_live_folders_save_state(spec),
        "zen_live_folders_observe" => zen_live_folders::wire_zen_live_folders_observe(spec),
        "zen_live_folders_on_action_button_click" => {
            zen_live_folders::wire_zen_live_folders_on_action_button_click(spec)
        }
        "zen_live_folders_on_tab_group_removed" => {
            zen_live_folders::wire_zen_live_folders_on_tab_group_removed(spec)
        }
        "zen_live_folders_get_syncable_folder_data" => {
            zen_live_folders::wire_zen_live_folders_get_syncable_folder_data(spec)
        }
        "zen_live_folders_adopt_synced_folder" => {
            zen_live_folders::wire_zen_live_folders_adopt_synced_folder(spec)
        }
        "live_folder_refresh" => live_folder::wire_live_folder_refresh(spec),
        "live_folder_stop" => live_folder::wire_live_folder_stop(spec),
        "live_folder_fetch_live_folder" => live_folder::wire_live_folder_fetch_live_folder(spec),
        "live_folder_on_action_button_click" => {
            live_folder::wire_live_folder_on_action_button_click(spec)
        }
        "live_folder_request_save" => live_folder::wire_live_folder_request_save(spec),
        "live_folder_sniff_charset" => live_folder::wire_live_folder_sniff_charset(spec),
        "live_folder_normalize_and_validate_encoding_label" => {
            live_folder::wire_live_folder_normalize_and_validate_encoding_label(spec)
        }
        "rss_provider_fetch_items" => rss_provider::wire_rss_provider_fetch_items(spec),
        "rss_provider_get_metadata" => rss_provider::wire_rss_provider_get_metadata(spec),
        "rss_provider_build_radio_option" => {
            rss_provider::wire_rss_provider_build_radio_option(spec)
        }
        "rss_provider_build_item_limit_options" => {
            rss_provider::wire_rss_provider_build_item_limit_options(spec)
        }
        "rss_provider_build_time_range_options" => {
            rss_provider::wire_rss_provider_build_time_range_options(spec)
        }
        "rss_provider_options" => rss_provider::wire_rss_provider_options(spec),
        "rss_provider_serialize" => rss_provider::wire_rss_provider_serialize(spec),
        "github_provider_fetch_items" => github_provider::wire_github_provider_fetch_items(spec),
        "github_provider_build_search_options" => {
            github_provider::wire_github_provider_build_search_options(spec)
        }
        "github_provider_options" => github_provider::wire_github_provider_options(spec),
        "zen_kbs_normalize_modifiers" => zen_kbs::wire_zen_kbs_normalize_modifiers(spec),
        "zen_kbs_binding_from" => zen_kbs::wire_zen_kbs_binding_from(spec),
        "zen_kbs_binding_from_legacy" => zen_kbs::wire_zen_kbs_binding_from_legacy(spec),
        "zen_kbs_binding_from_attributes" => zen_kbs::wire_zen_kbs_binding_from_attributes(spec),
        "zen_kbs_same_binding" => zen_kbs::wire_zen_kbs_same_binding(spec),
        "zen_kbs_default_binding_of" => zen_kbs::wire_zen_kbs_default_binding_of(spec),
        "zen_kbs_legacy_file_path" => zen_kbs::wire_zen_kbs_legacy_file_path(spec),
        "zen_kbs_conflicts_enabled" => zen_kbs::wire_zen_kbs_conflicts_enabled(spec),
        "zen_kbs_get_conflict" => zen_kbs::wire_zen_kbs_get_conflict(spec),
        "zen_kbs_get_default_conflict" => zen_kbs::wire_zen_kbs_get_default_conflict(spec),
        "zen_kbs_set_conflict" => zen_kbs::wire_zen_kbs_set_conflict(spec),
        "zen_kbs_apply_default_conflicts" => zen_kbs::wire_zen_kbs_apply_default_conflicts(spec),
        "zen_kbs_add_keys" => zen_kbs::wire_zen_kbs_add_keys(spec),
        "zen_kbs_get_shortcut" => zen_kbs::wire_zen_kbs_get_shortcut(spec),
        "zen_mods_style_sheet_path" => zen_mods::wire_zen_mods_style_sheet_path(spec),
        "zen_mods_update_pref" => zen_mods::wire_zen_mods_update_pref(spec),
        "zen_mods_handle_disable_mods" => zen_mods::wire_zen_mods_handle_disable_mods(spec),
        "zen_mods_get_stylesheet_path_for_mod" => {
            zen_mods::wire_zen_mods_get_stylesheet_path_for_mod(spec)
        }
        "zen_mods_mods_root_path" => zen_mods::wire_zen_mods_mods_root_path(spec),
        "zen_mods_mods_data_file" => zen_mods::wire_zen_mods_mods_data_file(spec),
        "zen_mods_compare_versions" => zen_mods::wire_zen_mods_compare_versions(spec),
        "zen_mods_compose_mod_api_url" => zen_mods::wire_zen_mods_compose_mod_api_url(spec),
        "zen_mods_sanitize_mod_name" => zen_mods::wire_zen_mods_sanitize_mod_name(spec),
        "zen_mods_enable_mod" => zen_mods::wire_zen_mods_enable_mod(spec),
        "zen_mods_disable_mod" => zen_mods::wire_zen_mods_disable_mod(spec),
        "zen_mods_update_mods" => zen_mods::wire_zen_mods_update_mods(spec),
        "zen_mods_is_mod_installed" => zen_mods::wire_zen_mods_is_mod_installed(spec),
        "zen_settings_observe" => zen_settings::wire_zen_settings_observe(spec),
        "zen_settings_remove_mod" => zen_settings::wire_zen_settings_remove_mod(spec),
        "zen_settings_disable_mod" => zen_settings::wire_zen_settings_disable_mod(spec),
        "zen_settings_enable_mod" => zen_settings::wire_zen_settings_enable_mod(spec),
        "zen_settings_check_for_update_click" => {
            zen_settings::wire_zen_settings_check_for_update_click(spec)
        }
        "zen_settings_check_for_theme_updates" => {
            zen_settings::wire_zen_settings_check_for_theme_updates(spec)
        }
        "zen_settings_mods_list" => zen_settings::wire_zen_settings_mods_list(spec),
        "zen_settings_init_import_export" => {
            zen_settings::wire_zen_settings_init_import_export(spec)
        }
        "zen_settings_import_themes" => zen_settings::wire_zen_settings_import_themes(spec),
        "zen_settings_init_disable_all" => zen_settings::wire_zen_settings_init_disable_all(spec),
        "zen_settings_export_themes" => zen_settings::wire_zen_settings_export_themes(spec),
        "zen_settings_init" => zen_settings::wire_zen_settings_init(spec),
        "zen_settings_build_mods_list" => zen_settings::wire_zen_settings_build_mods_list(spec),
        "zen_settings_promise" => zen_settings::wire_zen_settings_promise(spec),
        "zen_settings_trigger_build_update_without_rebuild" => {
            zen_settings::wire_zen_settings_trigger_build_update_without_rebuild(spec)
        }
        "settings_shortcuts_keys" => settings_shortcuts::wire_settings_shortcuts_keys(spec),
        "settings_shortcuts_open_extension" => {
            settings_shortcuts::wire_settings_shortcuts_open_extension(spec)
        }
        "settings_shortcuts_refresh_row" => {
            settings_shortcuts::wire_settings_shortcuts_refresh_row(spec)
        }
        "settings_shortcuts_remove" => settings_shortcuts::wire_settings_shortcuts_remove(spec),
        "settings_shortcuts_reset" => settings_shortcuts::wire_settings_shortcuts_reset(spec),
        "settings_shortcuts_window" => settings_shortcuts::wire_settings_shortcuts_window(spec),
        "settings_commit" => settings_primitives::wire_settings_commit(spec),
        "settings_is_hidden_within" => settings_primitives::wire_settings_is_hidden_within(spec),
        "settings_is_toggle" => settings_primitives::wire_settings_is_toggle(spec),
        "settings_matches" => settings_primitives::wire_settings_matches(spec),
        "settings_on_pane_shown" => settings_primitives::wire_settings_on_pane_shown(spec),
        "settings_set_disabled" => settings_primitives::wire_settings_set_disabled(spec),
        "settings_trigger_display" => settings_primitives::wire_settings_trigger_display(spec),
        "settings_window_type" => settings_primitives::wire_settings_window_type(spec),
        "settings_window_url" => settings_primitives::wire_settings_window_url(spec),
        "settings_words" => settings_primitives::wire_settings_words(spec),
        "urlbar_can_copy_url" => urlbar::wire_urlbar_can_copy_url(spec),
        "urlbar_update_copy_url_button" => urlbar::wire_urlbar_update_copy_url_button(spec),
        "urlbar_database" => urlbar::wire_urlbar_database(spec),
        "urlbar_should_prioritize" => urlbar::wire_urlbar_should_prioritize(spec),
        "urlbar_get_deprioritize_index" => urlbar::wire_urlbar_get_deprioritize_index(spec),
        "urlbar_sort_commands_by_priority" => urlbar::wire_urlbar_sort_commands_by_priority(spec),
        "urlbar_handle_urlbar_close" => urlbar::wire_urlbar_handle_urlbar_close(spec),
        "urlbar_register_zen_urlbar_providers" => {
            urlbar::wire_urlbar_register_zen_urlbar_providers(spec)
        }
        "urlbar_add_data_to_lazy" => urlbar::wire_urlbar_add_data_to_lazy(spec),
        "urlbar_name" => urlbar::wire_urlbar_name(spec),
        "urlbar_calculate_fuzzy_score" => urlbar::wire_urlbar_calculate_fuzzy_score(spec),
        "urlbar_get_priority" => urlbar::wire_urlbar_get_priority(spec),
        "urlbar_format_value_sync" => urlbar::wire_urlbar_format_value_sync(spec),
        "urlbar_label_for" => urlbar::wire_urlbar_label_for(spec),
        "urlbar_get_view_update" => urlbar::wire_urlbar_get_view_update(spec),
        "manager_link_click_set_last_link_click_data" => {
            glance::wire_manager_link_click_set_last_link_click_data(spec)
        }
        "zap_dissolve_mix1" => zap_dissolve::wire_zap_dissolve_mix1(spec),
        "zap_dissolve_hash1" => zap_dissolve::wire_zap_dissolve_hash1(spec),
        "zap_dissolve_hash2" => zap_dissolve::wire_zap_dissolve_hash2(spec),
        "zap_dissolve_hash3" => zap_dissolve::wire_zap_dissolve_hash3(spec),
        "zap_dissolve_to_ndc" => zap_dissolve::wire_zap_dissolve_to_ndc(spec),
        "zap_dissolve_particle_pixel_pos" => {
            zap_dissolve::wire_zap_dissolve_particle_pixel_pos(spec)
        }
        "zap_dissolve_rotate2_d" => zap_dissolve::wire_zap_dissolve_rotate2_d(spec),
        "zap_dissolve_animated_position" => zap_dissolve::wire_zap_dissolve_animated_position(spec),
        "zap_dissolve_set_uniform1f" => zap_dissolve::wire_zap_dissolve_set_uniform1f(spec),
        "zap_dissolve_get_element_by_id" => zap_dissolve::wire_zap_dissolve_get_element_by_id(spec),
        "zap_dissolve_compile_shader" => zap_dissolve::wire_zap_dissolve_compile_shader(spec),
        "zap_dissolve_request_draw" => zap_dissolve::wire_zap_dissolve_request_draw(spec),
        "zap_dissolve_initialize" => zap_dissolve::wire_zap_dissolve_initialize(spec),
        "zap_dissolve_get_image_data" => zap_dissolve::wire_zap_dissolve_get_image_data(spec),
        "zap_dissolve_resize_canvas_to_client_size" => {
            zap_dissolve::wire_zap_dissolve_resize_canvas_to_client_size(spec)
        }
        "zap_dissolve_draw" => zap_dissolve::wire_zap_dissolve_draw(spec),
        "zap_dissolve_reset_for_next_run" => {
            zap_dissolve::wire_zap_dissolve_reset_for_next_run(spec)
        }
        "zap_dissolve_tear_down" => zap_dissolve::wire_zap_dissolve_tear_down(spec),
        "zap_dissolve_initialize_elements" => {
            zap_dissolve::wire_zap_dissolve_initialize_elements(spec)
        }
        "zap_dissolve_create_program" => zap_dissolve::wire_zap_dissolve_create_program(spec),
        "zap_dissolve_dissolve" => zap_dissolve::wire_zap_dissolve_dissolve(spec),
        "zap_dissolve_bind_parameters" => zap_dissolve::wire_zap_dissolve_bind_parameters(spec),
        "zap_overlay_mode" => zap_overlay::wire_zap_overlay_mode(spec),
        "zap_overlay_handle_select_component_select" => {
            zap_overlay::wire_zap_overlay_handle_select_component_select(spec)
        }
        "zap_overlay_cancel_zap" => zap_overlay::wire_zap_overlay_cancel_zap(spec),
        "zap_overlay_on_zap_update" => zap_overlay::wire_zap_overlay_on_zap_update(spec),
        "zap_overlay_end_zap_preview" => zap_overlay::wire_zap_overlay_end_zap_preview(spec),
        "zap_overlay_tear_down" => zap_overlay::wire_zap_overlay_tear_down(spec),
        "zap_overlay_handle_event" => zap_overlay::wire_zap_overlay_handle_event(spec),
        "zap_overlay_initialize" => zap_overlay::wire_zap_overlay_initialize(spec),
        "zap_overlay_get_next_dissolve_effect" => {
            zap_overlay::wire_zap_overlay_get_next_dissolve_effect(spec)
        }
        "zap_overlay_preview_zap" => zap_overlay::wire_zap_overlay_preview_zap(spec),
        "zap_overlay_update_zap_list" => zap_overlay::wire_zap_overlay_update_zap_list(spec),
        "zap_overlay_unzap" => zap_overlay::wire_zap_overlay_unzap(spec),
        "zap_bar_on_unhover" => zap_bar::wire_zap_bar_on_unhover(spec),
        "zap_bar_on_hover" => zap_bar::wire_zap_bar_on_hover(spec),
        "zap_bar_will_update" => zap_bar::wire_zap_bar_will_update(spec),
        "zap_bar_close_find_bar" => zap_bar::wire_zap_bar_close_find_bar(spec),
        "zap_bar_send" => zap_bar::wire_zap_bar_send(spec),
        "zap_bar_render" => zap_bar::wire_zap_bar_render(spec),
        "media_controller_card_for_browser" => {
            media_controller::wire_media_controller_card_for_browser(spec)
        }
        "media_controller_format_seconds_to_time" => {
            media_controller::wire_media_controller_format_seconds_to_time(spec)
        }
        "media_controller_front_card" => media_controller::wire_media_controller_front_card(spec),
        "media_controller_has_visible_cards" => {
            media_controller::wire_media_controller_has_visible_cards(spec)
        }
        "media_controller_ordered_cards" => {
            media_controller::wire_media_controller_ordered_cards(spec)
        }
        "media_controller_sharing_card_for_browser" => {
            media_controller::wire_media_controller_sharing_card_for_browser(spec)
        }
        "session_manager_data" => session_manager::wire_session_manager_data(spec),
        "session_manager_data_without_cloning" => {
            session_manager::wire_session_manager_data_without_cloning(spec)
        }
        "session_manager_sidebar" => session_manager::wire_session_manager_sidebar(spec),
        "session_manager_sidebar_without_cloning" => {
            session_manager::wire_session_manager_sidebar_without_cloning(spec)
        }
        "session_manager_store_file_path" => {
            session_manager::wire_session_manager_store_file_path(spec)
        }
        "session_manager_backup_folder_path" => {
            session_manager::wire_session_manager_backup_folder_path(spec)
        }
        "session_manager_debounce_regeneration" => {
            session_manager::wire_session_manager_debounce_regeneration(spec)
        }
        "session_manager_log" => session_manager::wire_session_manager_log(spec),
        "session_manager_should_collect_tab" => {
            session_manager::wire_session_manager_should_collect_tab(spec)
        }
        "session_manager_is_blank_tab_data" => {
            session_manager::wire_session_manager_is_blank_tab_data(spec)
        }
        "session_manager_is_better_tab_data" => {
            session_manager::wire_session_manager_is_better_tab_data(spec)
        }
        "session_manager_should_restore_only_pinned" => {
            session_manager::wire_session_manager_should_restore_only_pinned(spec)
        }
        "session_manager_should_restore_from_crash" => {
            session_manager::wire_session_manager_should_restore_from_crash(spec)
        }
        "session_manager_on_restoring_closed_window" => {
            session_manager::wire_session_manager_on_restoring_closed_window(spec)
        }
        "session_manager_filter_unpinned_tabs" => {
            session_manager::wire_session_manager_filter_unpinned_tabs(spec)
        }
        "session_manager_is_window_saveable" => {
            session_manager::wire_session_manager_is_window_saveable(spec)
        }
        "session_manager_collect_used_tabs_from_windows" => {
            session_manager::wire_session_manager_collect_used_tabs_from_windows(spec)
        }
        "session_manager_collect_tabs_data" => {
            session_manager::wire_session_manager_collect_tabs_data(spec)
        }
        "session_manager_get_sidebar_data" => {
            session_manager::wire_session_manager_get_sidebar_data(spec)
        }
        "pinned_tab_manager_on_tab_icon_changed" => {
            pinned_tab_manager::wire_pinned_tab_manager_on_tab_icon_changed(spec)
        }
        "pinned_tab_manager_on_tab_click" => {
            pinned_tab_manager::wire_pinned_tab_manager_on_tab_click(spec)
        }
        "pinned_tab_manager_reset_pin_changed_url" => {
            pinned_tab_manager::wire_pinned_tab_manager_reset_pin_changed_url(spec)
        }
        "pinned_tab_manager_remove_tab_containers_dragover_class" => {
            pinned_tab_manager::wire_pinned_tab_manager_remove_tab_containers_dragover_class(spec)
        }
        "pinned_tab_manager_drag_indicator" => {
            pinned_tab_manager::wire_pinned_tab_manager_drag_indicator(spec)
        }
        "pinned_tab_manager_on_tab_label_changed" => {
            pinned_tab_manager::wire_pinned_tab_manager_on_tab_label_changed(spec)
        }
        "pinned_tab_manager_log" => pinned_tab_manager::wire_pinned_tab_manager_log(spec),
        "pinned_tab_manager_max_essential_tabs" => {
            pinned_tab_manager::wire_pinned_tab_manager_max_essential_tabs(spec)
        }
        "pinned_tab_manager_get_tab_state" => {
            pinned_tab_manager::wire_pinned_tab_manager_get_tab_state(spec)
        }
        "pinned_tab_manager_on_reset_pin_button_mouse_over" => {
            pinned_tab_manager::wire_pinned_tab_manager_on_reset_pin_button_mouse_over(spec)
        }
        "pinned_tab_manager_on_reset_pin_button_mouse_out" => {
            pinned_tab_manager::wire_pinned_tab_manager_on_reset_pin_button_mouse_out(spec)
        }
        "pinned_tab_manager_expanded_sidebar_mode" => {
            pinned_tab_manager::wire_pinned_tab_manager_expanded_sidebar_mode(spec)
        }
        "pinned_tab_manager_add_pinned_tab_listener" => {
            pinned_tab_manager::wire_pinned_tab_manager_add_pinned_tab_listener(spec)
        }
        "pinned_tab_manager_on_pinned_tab_event" => {
            pinned_tab_manager::wire_pinned_tab_manager_on_pinned_tab_event(spec)
        }
        "pinned_tab_manager_edit_pinned_url" => {
            pinned_tab_manager::wire_pinned_tab_manager_edit_pinned_url(spec)
        }
        "migration_utils_arc_profile_id" => {
            migration_utils::wire_migration_utils_arc_profile_id(spec)
        }
        "migration_utils_arc_space_title" => {
            migration_utils::wire_migration_utils_arc_space_title(spec)
        }
        "migration_utils_arc_space_icon" => {
            migration_utils::wire_migration_utils_arc_space_icon(spec)
        }
        "migration_utils_arc_color" => migration_utils::wire_migration_utils_arc_color(spec),
        "migration_utils_color_brightness" => {
            migration_utils::wire_migration_utils_color_brightness(spec)
        }
        "migration_utils_arc_space_theme" => {
            migration_utils::wire_migration_utils_arc_space_theme(spec)
        }
        "migration_utils_space_theme_from_arc" => {
            migration_utils::wire_migration_utils_space_theme_from_arc(spec)
        }
        "migration_utils_clamp" => migration_utils::wire_migration_utils_clamp(spec),
        "migration_utils_pairs" => migration_utils::wire_migration_utils_pairs(spec),
        "migration_utils_normalize_url" => {
            migration_utils::wire_migration_utils_normalize_url(spec)
        }
        "migration_utils_children_of" => migration_utils::wire_migration_utils_children_of(spec),
        "migration_utils_convert" => migration_utils::wire_migration_utils_convert(spec),
        "migration_utils_filter_arc_plan" => {
            migration_utils::wire_migration_utils_filter_arc_plan(spec)
        }
        "migration_utils_of_profile" => migration_utils::wire_migration_utils_of_profile(spec),
        "migration_utils_bookmark_children_to_items" => {
            migration_utils::wire_migration_utils_bookmark_children_to_items(spec)
        }
        "migration_utils_flatten_tabs" => migration_utils::wire_migration_utils_flatten_tabs(spec),
        "profile_migrators_key" => profile_migrators::wire_profile_migrators_key(spec),
        "profile_migrators_display_name_l10n_id" => {
            profile_migrators::wire_profile_migrators_display_name_l10n_id(spec)
        }
        "profile_migrators_brand_image" => {
            profile_migrators::wire_profile_migrators_brand_image(spec)
        }
        "window_sync_add_sync_handler" => window_sync::wire_window_sync_add_sync_handler(spec),
        "window_sync_browser_windows_list" => {
            window_sync::wire_window_sync_browser_windows_list(spec)
        }
        "window_sync_delegate_generic_sync_event" => {
            window_sync::wire_window_sync_delegate_generic_sync_event(spec)
        }
        "window_sync_enqueue_swap" => window_sync::wire_window_sync_enqueue_swap(spec),
        "window_sync_first_synced_window" => {
            window_sync::wire_window_sync_first_synced_window(spec)
        }
        "window_sync_get_active_tab_from_other_windows" => {
            window_sync::wire_window_sync_get_active_tab_from_other_windows(spec)
        }
        "window_sync_get_item_from_window" => {
            window_sync::wire_window_sync_get_item_from_window(spec)
        }
        "window_sync_get_tab_entries_from_cache" => {
            window_sync::wire_window_sync_get_tab_entries_from_cache(spec)
        }
        "window_sync_handle_next_event_internal" => {
            window_sync::wire_window_sync_handle_next_event_internal(spec)
        }
        "window_sync_init" => window_sync::wire_window_sync_init(spec),
        "window_sync_log" => window_sync::wire_window_sync_log(spec),
        "window_sync_maybe_flush_tab_state" => {
            window_sync::wire_window_sync_maybe_flush_tab_state(spec)
        }
        "window_sync_maybe_sync_attribute_change" => {
            window_sync::wire_window_sync_maybe_sync_attribute_change(spec)
        }
        "window_sync_new_tab_sync_id" => window_sync::wire_window_sync_new_tab_sync_id(spec),
        "window_sync_on_zen_tab_icon_changed" => {
            window_sync::wire_window_sync_on_zen_tab_icon_changed(spec)
        }
        "window_sync_on_zen_tab_label_changed" => {
            window_sync::wire_window_sync_on_zen_tab_label_changed(spec)
        }
        "window_sync_on_tab_added_to_essentials" => {
            window_sync::wire_window_sync_on_tab_added_to_essentials(spec)
        }
        "window_sync_on_tab_group_moved" => window_sync::wire_window_sync_on_tab_group_moved(spec),
        "window_sync_on_tab_group_update" => {
            window_sync::wire_window_sync_on_tab_group_update(spec)
        }
        "window_sync_on_tab_move" => window_sync::wire_window_sync_on_tab_move(spec),
        "window_sync_on_tab_removed_from_essentials" => {
            window_sync::wire_window_sync_on_tab_removed_from_essentials(spec)
        }
        "window_sync_on_tab_ungrouped" => window_sync::wire_window_sync_on_tab_ungrouped(spec),
        "window_sync_propagate_workspaces_to_all_windows" => {
            window_sync::wire_window_sync_propagate_workspaces_to_all_windows(spec)
        }
        "window_sync_remove_sync_handler" => {
            window_sync::wire_window_sync_remove_sync_handler(spec)
        }
        "window_sync_run_on_all_windows" => window_sync::wire_window_sync_run_on_all_windows(spec),
        "window_sync_run_on_all_windows_async" => {
            window_sync::wire_window_sync_run_on_all_windows_async(spec)
        }
        "window_sync_set_pinned_initial_state" => {
            window_sync::wire_window_sync_set_pinned_initial_state(spec)
        }
        "window_sync_set_pinned_url" => window_sync::wire_window_sync_set_pinned_url(spec),
        "window_sync_sync_item_for_all_windows" => {
            window_sync::wire_window_sync_sync_item_for_all_windows(spec)
        }
        "window_sync_sync_tab_subtitle" => window_sync::wire_window_sync_sync_tab_subtitle(spec),
        "window_sync_uninit" => window_sync::wire_window_sync_uninit(spec),
        "window_sync_with_tab_swap_in_flight" => {
            window_sync::wire_window_sync_with_tab_swap_in_flight(spec)
        }
        "space_creation_connected_move_callback" => {
            space_creation::wire_space_creation_connected_move_callback(spec)
        }
        "space_creation_current_profile" => {
            space_creation::wire_space_creation_current_profile(spec)
        }
        "space_creation_elements_to_disable" => {
            space_creation::wire_space_creation_elements_to_disable(spec)
        }
        "space_creation_on_profile_command" => {
            space_creation::wire_space_creation_on_profile_command(spec)
        }
        "space_creation_on_profile_popup_command" => {
            space_creation::wire_space_creation_on_profile_popup_command(spec)
        }
        "space_creation_previous_workspace_id" => {
            space_creation::wire_space_creation_previous_workspace_id(spec)
        }
        "space_creation_set_current_profile" => {
            space_creation::wire_space_creation_set_current_profile(spec)
        }
        "space_creation_workspace_id" => space_creation::wire_space_creation_workspace_id(spec),
        "space_element_active" => space_element::wire_space_element_active(spec),
        "space_element_add_event_listener" => {
            space_element::wire_space_element_add_event_listener(spec)
        }
        "space_element_anchor_scroll_to_tab" => {
            space_element::wire_space_element_anchor_scroll_to_tab(spec)
        }
        "space_element_can_offer_scroll_to_tab" => {
            space_element::wire_space_element_can_offer_scroll_to_tab(spec)
        }
        "space_element_check_pins_existence" => {
            space_element::wire_space_element_check_pins_existence(spec)
        }
        "space_element_clear_theme_styles" => {
            space_element::wire_space_element_clear_theme_styles(spec)
        }
        "space_element_connected_callback" => {
            space_element::wire_space_element_connected_callback(spec)
        }
        "space_element_disconnected_callback" => {
            space_element::wire_space_element_disconnected_callback(spec)
        }
        "space_element_dispatch_event_from_scrollbox" => {
            space_element::wire_space_element_dispatch_event_from_scrollbox(spec)
        }
        "space_element_follow_own_overflow" => {
            space_element::wire_space_element_follow_own_overflow(spec)
        }
        "space_element_group_container" => space_element::wire_space_element_group_container(spec),
        "space_element_group_start_element" => {
            space_element::wire_space_element_group_start_element(spec)
        }
        "space_element_handle_event" => space_element::wire_space_element_handle_event(spec),
        "space_element_handle_popup_hidden" => {
            space_element::wire_space_element_handle_popup_hidden(spec)
        }
        "space_element_has_collapsed_pinned_tabs" => {
            space_element::wire_space_element_has_collapsed_pinned_tabs(spec)
        }
        "space_element_has_pinned_tabs" => space_element::wire_space_element_has_pinned_tabs(spec),
        "space_element_hide_scroll_to_tab" => {
            space_element::wire_space_element_hide_scroll_to_tab(spec)
        }
        "space_element_inherited_attributes" => {
            space_element::wire_space_element_inherited_attributes(spec)
        }
        "space_element_markup" => space_element::wire_space_element_markup(spec),
        "space_element_move_tab_to_button_markup" => {
            space_element::wire_space_element_move_tab_to_button_markup(spec)
        }
        "space_element_new_tab_button" => space_element::wire_space_element_new_tab_button(spec),
        "space_element_offer_new_tab_paste_and_search" => {
            space_element::wire_space_element_offer_new_tab_paste_and_search(spec)
        }
        "space_element_on_actions_command" => {
            space_element::wire_space_element_on_actions_command(spec)
        }
        "space_element_on_gradient_cache_changed" => {
            space_element::wire_space_element_on_gradient_cache_changed(spec)
        }
        "space_element_on_indicator_rename_finished" => {
            space_element::wire_space_element_on_indicator_rename_finished(spec)
        }
        "space_element_on_key" => space_element::wire_space_element_on_key(spec),
        "space_element_on_selected_tab_visibility" => {
            space_element::wire_space_element_on_selected_tab_visibility(spec)
        }
        "space_element_open_move_tabs_to_workspace_panel" => {
            space_element::wire_space_element_open_move_tabs_to_workspace_panel(spec)
        }
        "space_element_overflows" => space_element::wire_space_element_overflows(spec),
        "space_element_preview_clipboard" => {
            space_element::wire_space_element_preview_clipboard(spec)
        }
        "space_element_scroll_to_tab_button" => {
            space_element::wire_space_element_scroll_to_tab_button(spec)
        }
        "space_element_set_active" => space_element::wire_space_element_set_active(spec),
        "space_element_setup_new_tab_paste_and_search" => {
            space_element::wire_space_element_setup_new_tab_paste_and_search(spec)
        }
        "space_element_setup_scroll_to_selected_tab" => {
            space_element::wire_space_element_setup_scroll_to_selected_tab(spec)
        }
        "space_element_show_scroll_to_tab" => {
            space_element::wire_space_element_show_scroll_to_tab(spec)
        }
        "space_element_tab_pin_callback" => {
            space_element::wire_space_element_tab_pin_callback(spec)
        }
        "space_element_toggle" => space_element::wire_space_element_toggle(spec),
        "space_element_unwatch_new_tab_paste_modifier" => {
            space_element::wire_space_element_unwatch_new_tab_paste_modifier(spec)
        }
        "space_element_update_overflow" => space_element::wire_space_element_update_overflow(spec),
        "space_element_watch_new_tab_paste_modifier" => {
            space_element::wire_space_element_watch_new_tab_paste_modifier(spec)
        }
        "space_element_watch_selected_tab" => {
            space_element::wire_space_element_watch_selected_tab(spec)
        }
        "space_element_workspace_uuid" => space_element::wire_space_element_workspace_uuid(spec),
        "split_view_opposite_side" => split_view::wire_split_view_opposite_side(spec),
        "split_view_calculate_hover_side" => split_view::wire_split_view_calculate_hover_side(spec),
        "split_view_calculate_drop_side" => split_view::wire_split_view_calculate_drop_side(spec),
        "split_view_height_in_parent" => split_view::wire_split_view_height_in_parent(spec),
        "split_view_width_in_parent" => split_view::wire_split_view_width_in_parent(spec),
        "split_view_get_split_node_from_tab" => {
            split_view::wire_split_view_get_split_node_from_tab(spec)
        }
        "split_view_split_view_active" => split_view::wire_split_view_split_view_active(spec),
        "split_view_can_open_link_in_split_view" => {
            split_view::wire_split_view_can_open_link_in_split_view(spec)
        }
        "split_view_tab_browser_panel" => split_view::wire_split_view_tab_browser_panel(spec),
        "split_view_can_split" => split_view::wire_split_view_can_split(spec),
        "split_view_split_view_browsers" => split_view::wire_split_view_split_view_browsers(spec),
        "split_view_swap_field" => split_view::wire_split_view_swap_field(spec),
        "split_view_dispatch_item_event" => split_view::wire_split_view_dispatch_item_event(spec),
        "split_view_style_container" => split_view::wire_split_view_style_container(spec),
        "split_view_reset_container_style" => {
            split_view::wire_split_view_reset_container_style(spec)
        }
        "split_view_flush_style" => split_view::wire_split_view_flush_style(spec),
        "split_view_add_child" => split_view::wire_split_view_add_child(spec),
        "split_view_remove_node" => split_view::wire_split_view_remove_node(spec),
        "split_view_swap_nodes" => split_view::wire_split_view_swap_nodes(spec),
        "split_view_split_into_node" => split_view::wire_split_view_split_into_node(spec),
        "split_view_split_tabs" => split_view::wire_split_view_split_tabs(spec),
        "split_view_add_tab_to_split" => split_view::wire_split_view_add_tab_to_split(spec),
        "split_view_calculate_layout_tree" => {
            split_view::wire_split_view_calculate_layout_tree(spec)
        }
        "split_view_apply_grid_to_tabs" => split_view::wire_split_view_apply_grid_to_tabs(spec),
        "split_view_apply_grid_layout" => split_view::wire_split_view_apply_grid_layout(spec),
        "split_view_serialize_node" => split_view::wire_split_view_serialize_node(spec),
        "split_view_create_empty_split" => split_view::wire_split_view_create_empty_split(spec),
        "split_view_handle_tab_close" => split_view::wire_split_view_handle_tab_close(spec),
        "split_view_handle_tab_browser_discarded" => {
            split_view::wire_split_view_handle_tab_browser_discarded(spec)
        }
        "split_view_on_tab_select" => split_view::wire_split_view_on_tab_select(spec),
        "split_view_remove_tab_from_group" => {
            split_view::wire_split_view_remove_tab_from_group(spec)
        }
        "split_view_reset_tab_state" => split_view::wire_split_view_reset_tab_state(spec),
        "split_view_remove_group" => split_view::wire_split_view_remove_group(spec),
        "split_view_on_after_workspace_session_restore" => {
            split_view::wire_split_view_on_after_workspace_session_restore(spec)
        }
        "split_view_context_share_split_view" => {
            split_view::wire_split_view_context_share_split_view(spec)
        }
        "split_view_update_split_view" => split_view::wire_split_view_update_split_view(spec),
        "split_view_deactivate_current_split_view" => {
            split_view::wire_split_view_deactivate_current_split_view(spec)
        }
        "split_view_activate_split_view" => split_view::wire_split_view_activate_split_view(spec),
        "welcome_text_container" => welcome::wire_welcome_text_container(spec),
        "welcome_content_container" => welcome::wire_welcome_content_container(spec),
        "welcome_buttons_container" => welcome::wire_welcome_buttons_container(spec),
        "welcome_back_button" => welcome::wire_welcome_back_button(spec),
        "welcome_current_page" => welcome::wire_welcome_current_page(spec),
        "welcome_content" => welcome::wire_welcome_content(spec),
        "welcome_next" => welcome::wire_welcome_next(spec),
        "welcome_back" => welcome::wire_welcome_back(spec),
        "welcome_skip" => welcome::wire_welcome_skip(spec),
        "welcome_get_motion" => welcome::wire_welcome_get_motion(spec),
        "welcome_parse_xul" => welcome::wire_welcome_parse_xul(spec),
        "welcome_clear_browser_elements" => welcome::wire_welcome_clear_browser_elements(spec),
        "welcome_get_engines" => welcome::wire_welcome_get_engines(spec),
        "welcome_init_specific_engine" => welcome::wire_welcome_init_specific_engine(spec),
        "welcome_get_engine_by_name" => welcome::wire_welcome_get_engine_by_name(spec),
        "welcome_clone_engine" => welcome::wire_welcome_clone_engine(spec),
        "welcome_get_default_engine" => welcome::wire_welcome_get_default_engine(spec),
        "welcome_set_default_engine" => welcome::wire_welcome_set_default_engine(spec),
        "welcome_create_option" => welcome::wire_welcome_create_option(spec),
        "welcome_initialize_zen_welcome" => welcome::wire_welcome_initialize_zen_welcome(spec),
        "welcome_lock_window_size" => welcome::wire_welcome_lock_window_size(spec),
        "welcome_center_window_on_screen" => welcome::wire_welcome_center_window_on_screen(spec),
        "routing_takes_external" => routing::wire_routing_takes_external(spec),
        "routing_is_space_route" => routing::wire_routing_is_space_route(spec),
        "routing_is_displaying_workspace" => routing::wire_routing_is_displaying_workspace(spec),
        "routing_should_use_route_container" => {
            routing::wire_routing_should_use_route_container(spec)
        }
        "routing_should_skip_processing" => routing::wire_routing_should_skip_processing(spec),
        "routing_route_uri" => routing::wire_routing_route_uri(spec),
        "routing_is_route_matching" => routing::wire_routing_is_route_matching(spec),
        "routing_normalize_url" => routing::wire_routing_normalize_url(spec),
        "routing_open_space_routing_settings" => {
            routing::wire_routing_open_space_routing_settings(spec)
        }
        "routing_get_empty_route" => routing::wire_routing_get_empty_route(spec),
        "routing_get_route" => routing::wire_routing_get_route(spec),
        "routing_update_tab_close_count_state" => {
            routing::wire_routing_update_tab_close_count_state(spec)
        }
        "routing_on_add_selected_to_routing" => {
            routing::wire_routing_on_add_selected_to_routing(spec)
        }
        "routing_on_before_add_tab" => routing::wire_routing_on_before_add_tab(spec),
        "routing_route_startup_tab" => routing::wire_routing_route_startup_tab(spec),
        "routing_on_after_add_tab" => routing::wire_routing_on_after_add_tab(spec),
        "routing_should_defer_tab_selection" => {
            routing::wire_routing_should_defer_tab_selection(spec)
        }
        "routing_should_redirect_navigation" => {
            routing::wire_routing_should_redirect_navigation(spec)
        }
        "routing_add_route_for_selected" => routing::wire_routing_add_route_for_selected(spec),
        "about_is_rolling_version" => about::wire_about_is_rolling_version(spec),
        "about_build_date" => about::wire_about_build_date(spec),
        "about_arch" => about::wire_about_arch(spec),
        "about_build_info" => about::wire_about_build_info(spec),
        "about_update_version" => about::wire_about_update_version(spec),
        "about_release_notes_url" => about::wire_about_release_notes_url(spec),
        "about_manual_update_url" => about::wire_about_manual_update_url(spec),
        "about_check_for_updates" => about::wire_about_check_for_updates(spec),
        "about_start_download" => about::wire_about_start_download(spec),
        "about_update" => about::wire_about_update(spec),
        "about_stop_update_checks" => about::wire_about_stop_update_checks(spec),
        "about_destroy" => about::wire_about_destroy(spec),
        "about_open_link" => about::wire_about_open_link(spec),
        "about_init_version" => about::wire_about_init_version(spec),
        "about_add_event_listener" => about::wire_about_add_event_listener(spec),
        "about_copy_build_info" => about::wire_about_copy_build_info(spec),
        "about_init_links" => about::wire_about_init_links(spec),
        "about_init_updater" => about::wire_about_init_updater(spec),
        "about_show" => about::wire_about_show(spec),
        "about_restart_to_update" => about::wire_about_restart_to_update(spec),
        "about_on_update_status" => about::wire_about_on_update_status(spec),
        "compact_mode_preference" => compact_mode::wire_compact_mode_preference(spec),
        "compact_mode_should_be_compact" => compact_mode::wire_compact_mode_should_be_compact(spec),
        "compact_mode_sidebar" => compact_mode::wire_compact_mode_sidebar(spec),
        "compact_mode_sidebar_is_on_right" => {
            compact_mode::wire_compact_mode_sidebar_is_on_right(spec)
        }
        "compact_mode_update_sidebar_is_on_right" => {
            compact_mode::wire_compact_mode_update_sidebar_is_on_right(spec)
        }
        "compact_mode_toggle_sidebar" => compact_mode::wire_compact_mode_toggle_sidebar(spec),
        "compact_mode_hide_sidebar" => compact_mode::wire_compact_mode_hide_sidebar(spec),
        "compact_mode_hide_toolbar" => compact_mode::wire_compact_mode_hide_toolbar(spec),
        "compact_mode_hide_both" => compact_mode::wire_compact_mode_hide_both(spec),
        "compact_mode_dispatch_layout_update" => {
            compact_mode::wire_compact_mode_dispatch_layout_update(spec)
        }
        "compact_mode_can_hide_sidebar" => compact_mode::wire_compact_mode_can_hide_sidebar(spec),
        "compact_mode_can_hide_toolbar" => compact_mode::wire_compact_mode_can_hide_toolbar(spec),
        "compact_mode_add_has_polyfill_observer" => {
            compact_mode::wire_compact_mode_add_has_polyfill_observer(spec)
        }
        "compact_mode_add_mouse_actions" => compact_mode::wire_compact_mode_add_mouse_actions(spec),
        "compact_mode_get_crossed_edge" => compact_mode::wire_compact_mode_get_crossed_edge(spec),
        "compact_mode_position_in_bounds" => {
            compact_mode::wire_compact_mode_position_in_bounds(spec)
        }
        "compact_mode_collapse_tracked_element" => {
            compact_mode::wire_compact_mode_collapse_tracked_element(spec)
        }
        "compact_mode_on_outside_mouse_tracker_exit" => {
            compact_mode::wire_compact_mode_on_outside_mouse_tracker_exit(spec)
        }
        "compact_mode_clear_all_hover_states" => {
            compact_mode::wire_compact_mode_clear_all_hover_states(spec)
        }
        "compact_mode_is_sidebar_potentially_open" => {
            compact_mode::wire_compact_mode_is_sidebar_potentially_open(spec)
        }
        "zen_folder_is_zen_folder" => zen_folder::wire_zen_folder_is_zen_folder(spec),
        "zen_folder_icon" => zen_folder::wire_zen_folder_icon(spec),
        "zen_folder_group" => zen_folder::wire_zen_folder_group(spec),
        "zen_folder_active_groups" => zen_folder::wire_zen_folder_active_groups(spec),
        "zen_folder_child_active_groups" => zen_folder::wire_zen_folder_child_active_groups(spec),
        "zen_folder_all_items" => zen_folder::wire_zen_folder_all_items(spec),
        "zen_folder_all_items_recursive" => zen_folder::wire_zen_folder_all_items_recursive(spec),
        "zen_folder_rename" => zen_folder::wire_zen_folder_rename(spec),
        "zen_folder_create_subfolder" => zen_folder::wire_zen_folder_create_subfolder(spec),
        "zen_folder_unpack_tabs" => zen_folder::wire_zen_folder_unpack_tabs(spec),
        "zen_folder_add_tabs" => zen_folder::wire_zen_folder_add_tabs(spec),
        "zen_folder_pinned" => zen_folder::wire_zen_folder_pinned(spec),
        "zen_folder_set_pinned" => zen_folder::wire_zen_folder_set_pinned(spec),
        "zen_folder_icon_url" => zen_folder::wire_zen_folder_icon_url(spec),
        "zen_folder_reset_button" => zen_folder::wire_zen_folder_reset_button(spec),
        "zen_folder_root_most_collapsed_folder" => {
            zen_folder::wire_zen_folder_root_most_collapsed_folder(spec)
        }
        "zen_folder_unload_all_tabs" => zen_folder::wire_zen_folder_unload_all_tabs(spec),
        "zen_folder_unload_all_active_tabs" => {
            zen_folder::wire_zen_folder_unload_all_active_tabs(spec)
        }
        "zen_folder_on_click" => zen_folder::wire_zen_folder_on_click(spec),
        "zen_folder_connected_callback" => zen_folder::wire_zen_folder_connected_callback(spec),
        "ui_manager_spring_progress" => ui_manager::wire_ui_manager_spring_progress(spec),
        "ui_manager_spring_visual_duration" => {
            ui_manager::wire_ui_manager_spring_visual_duration(spec)
        }
        "ui_manager_map" => ui_manager::wire_ui_manager_map(spec),
        "ui_manager_animate_spring" => ui_manager::wire_ui_manager_animate_spring(spec),
        "ui_manager_handle_new_tab" => ui_manager::wire_ui_manager_handle_new_tab(spec),
        "ui_manager_matches_close_token" => ui_manager::wire_ui_manager_matches_close_token(spec),
        "ui_manager_is_owner" => ui_manager::wire_ui_manager_is_owner(spec),
        "ui_manager_revert_urlbar" => ui_manager::wire_ui_manager_revert_urlbar(spec),
        "ui_manager_on_urlbar_open" => ui_manager::wire_ui_manager_on_urlbar_open(spec),
        "ui_manager_on_urlbar_close" => ui_manager::wire_ui_manager_on_urlbar_close(spec),
        "ui_manager_enable_commands_mode" => ui_manager::wire_ui_manager_enable_commands_mode(spec),
        "ui_manager_get_open_uilink_where" => {
            ui_manager::wire_ui_manager_get_open_uilink_where(spec)
        }
        "ui_manager_generate_uuidv4" => ui_manager::wire_ui_manager_generate_uuidv4(spec),
        "ui_manager_update" => ui_manager::wire_ui_manager_update(spec),
        "ui_manager_show_toast" => ui_manager::wire_ui_manager_show_toast(spec),
        "ui_manager_hide_toast" => ui_manager::wire_ui_manager_hide_toast(spec),
        "ui_manager_update_tabs_toolbar" => ui_manager::wire_ui_manager_update_tabs_toolbar(spec),
        "ui_manager_add_popup_tracking_attribute" => {
            ui_manager::wire_ui_manager_add_popup_tracking_attribute(spec)
        }
        "ui_manager_remove_popup_tracking_attribute" => {
            ui_manager::wire_ui_manager_remove_popup_tracking_attribute(spec)
        }
        "ui_manager_create_valid_xultext" => ui_manager::wire_ui_manager_create_valid_xultext(spec),
        "pgo_training_log" => pgo_training::wire_pgo_training_log(spec),
        "pgo_training_training_pages" => pgo_training::wire_pgo_training_training_pages(spec),
        "pgo_training_accent" => pgo_training::wire_pgo_training_accent(spec),
        "pgo_training_now" => pgo_training::wire_pgo_training_now(spec),
        "pgo_training_command" => pgo_training::wire_pgo_training_command(spec),
        "pgo_training_page" => pgo_training::wire_pgo_training_page(spec),
        "pgo_training_toggle_compact_mode" => {
            pgo_training::wire_pgo_training_toggle_compact_mode(spec)
        }
        "pgo_training_enter_compact_mode" => {
            pgo_training::wire_pgo_training_enter_compact_mode(spec)
        }
        "pgo_training_leave_compact_mode" => {
            pgo_training::wire_pgo_training_leave_compact_mode(spec)
        }
        "pgo_training_top_browsing_context" => {
            pgo_training::wire_pgo_training_top_browsing_context(spec)
        }
        "pgo_training_boost" => pgo_training::wire_pgo_training_boost(spec),
        "pgo_training_clear_boost" => pgo_training::wire_pgo_training_clear_boost(spec),
        "ui_component_listen_browser_tabs_progress" => {
            ui_component::wire_ui_component_listen_browser_tabs_progress(spec)
        }
        "ui_component_listen_browser_progress" => {
            ui_component::wire_ui_component_listen_browser_progress(spec)
        }
        "little_window_window_size" => little_window::wire_little_window_window_size(spec),
        "little_window_stored" => little_window::wire_little_window_stored(spec),
        "little_window_remember_window_size" => {
            little_window::wire_little_window_remember_window_size(spec)
        }
        "little_window_position_at_center" => {
            little_window::wire_little_window_position_at_center(spec)
        }
        "little_window_base_window" => little_window::wire_little_window_base_window(spec),
        "little_window_failure_text" => little_window::wire_little_window_failure_text(spec),
        "little_window_is_urlbar_only" => little_window::wire_little_window_is_urlbar_only(spec),
        "little_window_user_context_id" => little_window::wire_little_window_user_context_id(spec),
        "little_window_on_view_close" => little_window::wire_little_window_on_view_close(spec),
        "little_window_shorten_space_name" => {
            little_window::wire_little_window_shorten_space_name(spec)
        }
        "emoji_list" => emoji_ops::wire_emoji_list(spec),
        "svg_list" => emoji_ops::wire_svg_list(spec),
        "search_input" => emoji_ops::wire_search_input(spec),
        "clear_emojis" => emoji_ops::wire_clear_emojis(spec),
        "set_allow_none" => emoji_ops::wire_set_allow_none(spec),
        "select_emoji" => emoji_ops::wire_select_emoji(spec),
        "get_svgurl" => emoji_ops::wire_get_svgurl(spec),
        "downloads_disconnected_callback" => {
            library_sections::wire_downloads_disconnected_callback(spec)
        }
        "downloads_on_download_added" => library_sections::wire_downloads_on_download_added(spec),
        "downloads_on_download_removed" => {
            library_sections::wire_downloads_on_download_removed(spec)
        }
        "downloads_updated" => library_sections::wire_downloads_updated(spec),
        "downloads_on_shown" => library_sections::wire_downloads_on_shown(spec),
        "downloads_file_name" => library_sections::wire_downloads_file_name(spec),
        "downloads_matches_query" => library_sections::wire_downloads_matches_query(spec),
        "downloads_compute_visible" => library_sections::wire_downloads_compute_visible(spec),
        "downloads_icon_url" => library_sections::wire_downloads_icon_url(spec),
        "downloads_is_action_shown" => library_sections::wire_downloads_is_action_shown(spec),
        "ui_migration_version_get" => ui_migration::wire_ui_migration_version_get(spec),
        "ui_migration_version_set" => ui_migration::wire_ui_migration_version_set(spec),
        "ui_migration_clear_variables" => ui_migration::wire_ui_migration_clear_variables(spec),
        "ui_migration_migrate_v2" => ui_migration::wire_ui_migration_migrate_v2(spec),
        "ui_migration_migrate_v3" => ui_migration::wire_ui_migration_migrate_v3(spec),
        "ui_migration_migrate_v4" => ui_migration::wire_ui_migration_migrate_v4(spec),
        "ui_migration_migrate_v5" => ui_migration::wire_ui_migration_migrate_v5(spec),
        "ui_migration_migrate_v7" => ui_migration::wire_ui_migration_migrate_v7(spec),
        "ui_migration_migrate_v8" => ui_migration::wire_ui_migration_migrate_v8(spec),
        "ui_migration_migrate_v9" => ui_migration::wire_ui_migration_migrate_v9(spec),
        "common_utils_current_operating_system" => {
            common_utils::wire_common_utils_current_operating_system(spec)
        }
        "common_utils_browsers" => common_utils::wire_common_utils_browsers(spec),
        "common_utils_current_browser" => common_utils::wire_common_utils_current_browser(spec),
        "common_utils_is_active_window" => common_utils::wire_common_utils_is_active_window(spec),
        "common_utils_window_is_active" => common_utils::wire_common_utils_window_is_active(spec),
        "common_utils_foreach_window_as_active" => {
            common_utils::wire_common_utils_foreach_window_as_active(spec)
        }
        "common_utils_for_each_window_sync" => {
            common_utils::wire_common_utils_for_each_window_sync(spec)
        }
        "content_handler_child_modifiers_match" => {
            content_handler_child::wire_content_handler_child_modifiers_match(spec)
        }
        "content_handler_child_action_for_event" => {
            content_handler_child::wire_content_handler_child_action_for_event(spec)
        }
        "content_handler_child_send_click_data" => {
            content_handler_child::wire_content_handler_child_send_click_data(spec)
        }
        "content_handler_child_get_target" => {
            content_handler_child::wire_content_handler_child_get_target(spec)
        }
        "content_handler_child_on_mousedown" => {
            content_handler_child::wire_content_handler_child_on_mousedown(spec)
        }
        "content_handler_child_on_keydown" => {
            content_handler_child::wire_content_handler_child_on_keydown(spec)
        }
        "content_handler_parent_link_data" => {
            content_handler_parent::wire_content_handler_parent_link_data(spec)
        }
        "initialized_promise_promise_initialized" => {
            initialized_promise::wire_initialized_promise_promise_initialized(spec)
        }
        "initialized_promise_init" => initialized_promise::wire_initialized_promise_init(spec),
        "startup_delegates_play_window_sweep_animation" => {
            startup_delegates::wire_startup_delegates_play_window_sweep_animation(spec)
        }
        "marketplace_child_action_button" => {
            mods_marketplace::wire_marketplace_child_action_button(spec)
        }
        "marketplace_child_action_button_uninstall" => {
            mods_marketplace::wire_marketplace_child_action_button_uninstall(spec)
        }
        "marketplace_child_add_buttons" => {
            mods_marketplace::wire_marketplace_child_add_buttons(spec)
        }
        "marketplace_parent_mods_manager" => {
            mods_marketplace::wire_marketplace_parent_mods_manager(spec)
        }
        "marketplace_parent_update_child_processes" => {
            mods_marketplace::wire_marketplace_parent_update_child_processes(spec)
        }
        "download_animation_ease_in_out_quad" => {
            download_animation::wire_download_animation_ease_in_out_quad(spec)
        }
        "download_animation_clean_arc_animation" => {
            download_animation::wire_download_animation_clean_arc_animation(spec)
        }
        "download_animation_clean_box_animation_state" => {
            download_animation::wire_download_animation_clean_box_animation_state(spec)
        }
        "download_animation_clean_box_animation" => {
            download_animation::wire_download_animation_clean_box_animation(spec)
        }
        "download_animation_create_arc_animation_sequence" => {
            download_animation::wire_download_animation_create_arc_animation_sequence(spec)
        }
        "toasts_toast_container" => toasts::wire_toasts_toast_container(spec),
        "toasts_clear_timer" => toasts::wire_toasts_clear_timer(spec),
        "toasts_hide" => toasts::wire_toasts_hide(spec),
        "toasts_schedule_hide" => toasts::wire_toasts_schedule_hide(spec),
        "share_client_base_url" => share_client::wire_share_client_base_url(spec),
        "share_client_auth_headers" => share_client::wire_share_client_auth_headers(spec),
        "share_client_prune_cache" => share_client::wire_share_client_prune_cache(spec),
        "vertical_tabs_toggle_expand" => vertical_tabs::wire_vertical_tabs_toggle_expand(spec),
        "vertical_tabs_navigator_toolbox" => {
            vertical_tabs::wire_vertical_tabs_navigator_toolbox(spec)
        }
        "vertical_tabs_actual_window_buttons" => {
            vertical_tabs::wire_vertical_tabs_actual_window_buttons(spec)
        }
        "vertical_tabs_rebuild_urlbar_menus" => {
            vertical_tabs::wire_vertical_tabs_rebuild_urlbar_menus(spec)
        }
        "window_drag_screen_point" => window_drag_child::wire_window_drag_screen_point(spec),
        "window_drag_is_selectable_text" => {
            window_drag_child::wire_window_drag_is_selectable_text(spec)
        }
        "window_drag_parent_is_snapped" => {
            window_drag_parent::wire_window_drag_parent_is_snapped(spec)
        }
        "essentials_promo_update_pinned_height" => {
            essentials_promo::wire_essentials_promo_update_pinned_height(spec)
        }
        "essentials_promo_connected_callback" => {
            essentials_promo::wire_essentials_promo_connected_callback(spec)
        }
        "essentials_promo_remove" => essentials_promo::wire_essentials_promo_remove(spec),
        "essentials_promo_create" => essentials_promo::wire_essentials_promo_create(spec),
        "progress_bar_on_state_change" => progress_bar::wire_progress_bar_on_state_change(spec),
        "progress_bar_on_location_change" => {
            progress_bar::wire_progress_bar_on_location_change(spec)
        }
        "spaces_swipe_apply_threshold" => spaces_swipe::wire_spaces_swipe_apply_threshold(spec),
        "tokens_css_value" => tokens::wire_tokens_css_value(spec),
        other => Verdict::Unsupported {
            port: other.to_string(),
        },
    }
}
