// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub mod child_ops;
pub mod editor_ops;
pub mod lib;
pub mod manager_ops;
pub mod parent_ops;
pub mod selector_ops;
pub mod share_dialog;
pub mod share_dialog_lifecycle;
pub mod zap_bar_ops;
pub mod zap_dissolve;
pub mod zap_overlay_ops;

#[cfg(test)]
mod tests {
    include!("tests.rs");
}

pub use child_ops::{
    add_event_listeners, add_zap_selector, clear_zap_selectors, did_destroy, disable_picker_mode,
    disable_zap_mode, get_zap_selectors, handle_zap_bar_message, handle_zap_event, has_zap_entries,
    host_without_port, is_zap_mode_enabled, matching_focus_selectors, on_picker_selection,
    remove_event_listeners, remove_zap_selector, send_notify, send_to_zap_bar, send_zap_bar_update,
    start_picking_overlay, start_zapping_overlay, sweep_remove_unhide_attributes,
    sweep_remove_unhide_per_selector, sweep_set_unhide_attribute, temp_hide_zapped_element,
    temp_show_zapped_element, toggle_zap_mode, NotifyPayload, ZapBarEntry, ZapBarStatePayload,
    ZapBarUpdatePayload, ZapEvent, ZapSelectorAddPayload, ZapSelectorClearPayload,
    ZapSelectorRemovePayload, ZapSelectorsFacts,
};
pub use editor_ops::{
    add_picker_observer, append_code, common_fonts, delete_boost, disable_all_pickers,
    fetch_font_list, handle_close, init_arc_svg, init_color_picker, init_fonts, insert_code,
    is_dark_mode, kill_other_editor_instances, linked_browser, load_boost, on_boost_case_pressed,
    on_boost_size_pressed, on_close_pressed, on_code_back_button_pressed, on_code_button_pressed,
    on_code_editor_change, on_color_option_change, on_focus_button_pressed, on_font_button_click,
    on_font_change, on_font_dropdown_select, on_inspector_button_pressed, on_load_boost_click,
    on_mouse_down, on_mouse_move, on_mouse_up, on_name_text_click, on_picker_button_pressed,
    on_picker_picked_callback, on_save_boost_click, on_share_boost_pressed, on_theme_picker_click,
    on_toggle_disable, on_toggle_invert, on_update_code_button_visual,
    on_update_picker_button_visual, on_update_picker_observer, on_update_zap_button_visual,
    on_update_zap_value, on_zap_button_pressed, open_advanced_color_options,
    remove_picker_observer, reset_boost, resolve_font_slot, save_boost, set_dot_pos,
    set_secondary_dot_pos, shuffle_boost, to_xy, uninit_color_picker, update_all_visuals,
    update_arc_fill, update_button_toggle_visuals, update_case_button_visuals,
    update_circle_radius, update_color_control_slider_visuals, update_color_scheme,
    update_current_boost, update_dot, update_font_button_visuals, update_size_button_visuals,
    window_import_animation, zen_boosts_parent, BoostDataWrite, ColorOptionWrite, FontClickEvent,
    ImportAnimKeyframes, ImportAnimOptions, OpenerThemePicker, SetDotPosWritten,
    ShuffleBoostWritten, ToggleZapModePayload, PICKER_MODE_TOGGLE_QUERY, ZAP_MODE_TOGGLE_QUERY,
};
pub use lib::ZenBoostsManager;
pub use lib::{Boost, ZenBoost, ZenBoostStyle};
// store_path is deliberately NOT flat-re-exported: zen::boosts and
// zen::live_folders both expose `store_path` and zen/mod.rs glob-re-exports
// both, so a flat name would be an ambiguous glob re-export (cargo warning;
// the warning count is pinned). Canonical path: zen::boosts::manager_ops::
// store_path (manager_ops is a pub mod).
pub use manager_ops::{
    add_zap_selector_to_active, apply_size_override, are_tabs_on_right_side,
    boost_data_from_shared, can_boost_site, clear_zap_selectors_for_active, create_domain_entry,
    create_new_boost, delete_domain_entry, get_active_boost_id, get_domain_entry,
    get_empty_boost_entry, get_or_create_domain_entry, is_safe_shared_selector,
    is_valid_shared_domain, load_active_boost_from_store, load_boost_from_store,
    load_boosts_from_store, make_boost_active_for_domain, notify, read_boost_css,
    read_boosts_from_store, receive_boost, registered_boost_for_domain,
    remove_zap_selector_to_active, sanitize_shared_css, save_boost_to_store, selectors_for_mode,
    share_boost, sync_all_boosts_to_backend, sync_boost_to_backend, sync_workspace_accents,
    toggle_boost_active_for_domain, update_boost, update_boost_size_override, url, write_boost_css,
    write_to_disk, AccentColor, BoostEntry, ClearZapOutcome, CreatedBoost, DomainBoost,
    DomainBoostsEntry, DomainEntry, DotPos, EmptyBoostData, EmptyBoostEntry, LoadActiveDomainEntry,
    LoadedActiveBoost, LoadedBoost, NewDomainEntry, ShareBoostDialogArgs, SharedValue,
    WriteToDiskBoostEntry, WriteToDiskDomain, DEFAULT_BOOST_NAME, ID_EXPECTED_ERROR, SAVE_FILENAME,
    ZAP_ACTIVE_NULL_ERROR,
};
// NOTE — B245: share_dialog::observe (Q0418+Q0424) is NOT flat-re-exported:
// the canonical name `observe` is flat-exported by zen::mods (and carried by
// zen::boosts::manager_ops — Q0524), so a level re-export would fire the
// ambiguous glob warning (the store_path / B167 get_element_by_id lessons).
// Canonical path: zen::boosts::share_dialog::observe (the test binaries and
// the audit attribution use exactly that path).
// NOTE — B290: share_dialog::init (Q0417) follows the SAME rule: the
// canonical name `init` is flat-exported by zen::mods::marketplace (the
// B155 folders-init / B121-B172 sessionstore precedent chain) — NOT
// flat-re-exported; the canonical path is zen::boosts::share_dialog::init.
// NOTE — B273: editor_ops::observe (Q0456) follows the SAME rule (the third
// in-module `observe` — zen::boosts::editor_ops::observe is the canonical
// path; NOT flat-re-exported).
// NOTE — B275: selector_ops::handle_event (Q0594) follows the SAME rule —
// the flat boosts-level `handle_event` is CARRIED by zap_overlay_ops
// (Q0661 — the handleEvent family ×17 rows); the canonical path is
// zen::boosts::selector_ops::handle_event (NOT flat-re-exported).
// NOTE — B277: selector_ops::initialize_elements (Q0575) follows the
// SAME rule — the flat boosts-level `initialize_elements` is CARRIED by
// zap_dissolve (Q0629, B271); the canonical path is
// zen::boosts::selector_ops::initialize_elements (NOT flat-re-exported;
// the B258 initialize-triple precedent).
// NOTE — B295: editor_ops::uninit (Q0453) follows the SAME rule: the
// canonical name `uninit` is carried by zen::media (Q1945) and
// zen::sessionstore::zen_window_sync (Q2098 — the B121/B172 NOTE
// documents the zen-glob collision with the media module's `uninit`);
// the queue carries the `uninit` collision ×4 (Q0453/Q1840/Q1945/
// Q2098) — NOT flat-re-exported; the canonical path is
// zen::boosts::editor_ops::uninit (the B290 init / B273 observe
// precedent chain).
pub use parent_ops::set_zap_bar_visible;
pub use selector_ops::{
    cancel_select, clamp, find_best_exact_selector, get_selection, get_selection_path,
    handle_click, handle_mouse_move, handle_page_change, handle_select, hide_hover_div,
    hide_selector_component, remove_highlight, reset_hover_div, set_selector_component_position,
    set_state, show_highlight, show_hover_div, show_selector_component, update_highlight,
    update_path_text_field, STATE_SELECTED, STATE_SELECTING,
};
// (NOTE — B169: `get_element_by_id` is NOT re-exported at the boosts
// level from NEITHER `selector_ops` NOR `zap_dissolve` — both modules
// carry the same canonical name (the Q0578/Q0641 identical-shape pair)
// and a level re-export would fire the ambiguous glob warning (the
// B167 `connected_callback` lesson). The ports are reached via their
// full module paths — exactly what the test binaries and the audit
// attribution use.)
// (NOTE — B258: the SAME treatment for `initialize` — the canonical
// name is carried by THREE modules: `selector_ops` (Q0574, B257),
// `zap_overlay_ops` (Q0647) AND `zap_dissolve` (Q0628) — the B257
// flat-export is REVERTED and the family stays OFF the level re-export
// (the identical-shape initialize twins + the overlay delegate); full
// module paths for tests + audit.)
pub use share_dialog::{
    add_event_listener, boost_data, build_smooth_path, describe, distance, draw_screenshot,
    draw_signature, get_signature_length, init_signature, mouse_to_signature_coords,
    on_boost_info_button_pressed, on_get_pressed, on_left_pane_button_click,
    on_right_pane_button_click, reset_signature, serialize_signature, set_screenshot_hidden,
    signature_mouse_down, signature_mouse_move, signature_mouse_up, update_pane_button_style,
    DragDispatchDisposition, DragPointerEvent, PanState, SerializedSignature, ShareBoostData,
    ShareBoostEntry, ShareDialogBoost, SignaturePath, SignaturePoint, SignatureState,
};
// NOTE — B402: share_dialog_lifecycle::init (Q0423) follows the B290
// rule ONE STEP FURTHER: the canonical name `init` is NOT flat
// re-exported AND the module itself is SEPARATE from share_dialog.rs —
// the pre-existing `share_dialog::init` (Q0417) already carries the
// name in that module (two `pub fn init` in one module would be E0428),
// and the zen-level flat `init` rides zen::mods::marketplace (the
// B245/B155/B121-B172 precedent chain). The canonical path is
// zen::boosts::share_dialog_lifecycle::init. The OTHER FIVE canonical
// names of the module (init_icon/init_captured_site/
// init_screenshot_framing/scale/on_share_pressed — Q0425/Q0426/Q0428/
// Q0429/Q0433) are repo-wide UNIQUE (fn + type space checked at design
// time) and ride the flat re-export below.
pub use share_dialog_lifecycle::{
    init_captured_site, init_icon, init_screenshot_framing, on_share_pressed, scale,
    FramingDisposition, FramingEvent, FramingOutcome, ShareRequest, SharedBoostPayload,
};
pub use zap_bar_ops::{
    close_find_bar, on_hover, on_unhover, render, send, will_update, ZapBarHoverPayload,
    ZapBarRender, ZapBarRenderEntry, ZapBarState, ZEN_BOOST_ZAP_BAR_HOVER_MESSAGE,
    ZEN_BOOST_ZAP_BAR_UNHOVER_MESSAGE,
};
pub use zap_dissolve::{
    animated_position, bind_parameters, compile_shader, create_program, dissolve, draw,
    get_image_data, hash1, hash2, hash3, initialize_elements, mix1, particle_pixel_pos,
    request_draw, reset_for_next_run, resize_canvas_to_client_size, rotate2_d, set_uniform1f,
    to_ndc, GlVec2, GlVec4, Mat2, Shader, UniformLocation,
};
pub use zap_overlay_ops::{
    cancel_zap, end_zap_preview, for_each, get_next_dissolve_effect, handle_event,
    handle_select_component_select, mode, on_zap_update, preview_zap, tear_down, teardown_for_each,
    unzap, update_zap_list, ZapOverlay,
};
