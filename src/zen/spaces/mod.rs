// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub mod accent_color;
// (NOTE — B322: the add_swipe module is NOT glob-re-exported here:
// its `library_on_right` port collides with the zen::library glob
// name zen_library.rs:122 — the two-glob ambiguity would break the
// EXISTING consumers (the B317 lesson-79 mechanism; the B320/B321
// own-module precedent). The full path is the reached one:
// zen::spaces::add_swipe::*)
pub mod add_swipe;
pub mod bookmarks_storage;
pub mod change_listeners;
pub mod collapsible_pins;
pub mod color_compositing;
pub mod color_conversions;
pub mod color_outputs;
pub mod geometry;
pub mod gradient_alpha;
pub mod gradient_generator;
pub mod gradient_pipeline;
pub mod manager_getters;
pub mod media_queries;
pub mod overlay_math;
pub mod paint_pipeline;
pub mod picker_actions;
pub mod popup_listeners;
pub mod scrollbox;
pub mod space_creation;
pub mod space_element;
pub mod space_icons;
pub mod spaces_swipe;
pub mod tab_switch;
pub mod tests;
pub mod theme_structure;
pub mod theme_values;
pub mod wave_path;
pub mod window_resize;
pub mod workspace;
pub mod workspace_creation;
use workspace::Icon;

pub use accent_color::{get_native_accent_color, resolve_system_accent_color};
// (NOTE — B259: bookmarks_storage::get_changed_ids is NOT flat
// re-exported here: the canonical name collides with sync/engine_ops.rs:70
// (Q2912 DONE), which src/zen/mod.rs:73 globs into zen:: — the two-glob
// ambiguity would break the EXISTING sync consumer (the B317 lesson-79
// mechanism; the B322 add_swipe NOTE above + the sync/mod.rs:22-27
// observe precedent). The full path is the reached one:
// zen::spaces::bookmarks_storage::get_changed_ids. The carrier types
// ZenDbValue/ZenDbRow stay canonical-path too — generic DB vocabulary.)
pub use bookmarks_storage::{
    clear_changed_ids, get_bookmark_guids_by_workspace, get_bookmark_workspaces,
    get_last_change_timestamp, is_schema_current, update_last_change_timestamp,
};
pub use change_listeners::{
    add_change_listeners, remove_change_listeners, ChangeListener, ChangeListenerOptions,
};
pub use color_compositing::{
    blend_colors, composite_exact, composite_over_underlay, contrast_ratio, luminance,
};
pub use color_conversions::{
    linear_to_srgb, oklab_to_rgb, rgb_to_oklab, srgb_to_linear, to_gamma, to_linear,
};
pub use color_outputs::{
    get_browser_bg, hex_to_rgb, hsb_to_rgb, title_colors, toolbar_text_styles, TitleColors,
    K_TEXT_OPACITY, K_TEXT_TINT, TOOLBOX_TEXT_COLOR,
};
pub use geometry::{get_angle_from_position, get_distance_from_center, get_jsonpos, wrap};
pub use gradient_alpha::{
    layer_alpha, layer_intensity, mix_in_linear, mix_in_oklab, translucent_layer_alpha,
    window_alpha,
};
pub use gradient_generator::{
    add_color_to_custom_list, add_custom_color, browser_background_element,
    calculate_initial_position, cycle_texture, get_accent_color_for_ui, get_color_from_position,
    get_gradient_for_workspace, gradient_signature, handle_dark_mode_change,
    on_texture_handler_mouse_down, on_texture_mouse_move, on_texture_mouse_up,
    on_texture_wrapper_click, on_texture_wrapper_wheel, reset_custom_color_list, set_grain_layer,
    should_be_dark_mode, strength, toolbar_background_element, update_noise, AddCustomColor,
    CustomColorListItem, GradientCacheCarrier, GradientCacheEntry, GradientGenFacts, NoiseState,
    PaletteStyles, PickerLightnessState, TextureCycleState, TextureMovedState, TexturePointerState,
    TextureWheelState, WorkspaceGradientFacts, WorkspaceThemeFacts, K_EXPLICIT_BLACKWHITE_TYPE,
    K_EXPLICIT_LIGHTNESS_TYPE, K_GRAIN_DEFAULT, K_TEXTURES,
};
pub use gradient_pipeline::{get_gradient, K_CUSTOM_GRADIENT_ANGLE};
pub use manager_getters::{
    _cancel_swipe_animation, _fix_indicators_names, _handle_tab_selection, _hovering_sidebar,
    _should_change_to_tab, _should_show_tab, adopt_tab_into_space, after_load_init,
    all_pinned_containers, all_used_browsers, begin_session_restore_fragments,
    can_collect_session_restore_fragments, change_tab_workspace, change_to_empty_tab,
    change_workspace, change_workspace_from_command_line, change_workspace_shortcut,
    change_workspace_with_id, context_change_container_tab, context_share_workspace,
    create_workspace_element, create_workspace_tabs_section, current_window_is_syncing,
    delete_all_unpinned_tabs_in_workspace, delete_workspace_owned_tabs, find_tab_to_blur,
    finish_switch_animations, fire_space_uiupdate, fix_ctrl_tab_behavior, fix_tab_positions,
    flush_session_restore_fragments, get_active_workspace, get_context_id_if_needed,
    get_current_essentials_container, get_current_space_container_id, get_folder_root,
    get_session_restore_fragment, get_tabs_to_exclude, get_workspace_from_id, get_workspace_icon,
    get_workspaces, get_workspaces_for_session_store, handle_initial_tab, handle_tab_before_remove,
    initialize_empty_tab, initialize_workspace_bookmarks, initialize_workspace_navigation,
    initialize_workspace_tab_context_menus, invalidate_bookmark_containers,
    is_bookmark_in_another_workspace, is_changing_workspace, is_private_window,
    is_workspace_active, move_tab_to_workspace, observer_function, on_before_tab_select,
    perform_workspace_change, pinned_tab_count, pinned_tabs_container, prepare_new_workspace,
    private_window_or_disabled, propagate_workspace_data, push_tab_and_glance, recurse_folder,
    remove_workspace, reorder_workspace, reorganize_tabs_after_welcome, reset_essentials_position,
    resolve_workspace_from_clistring, save_workspace, session_restore_anchor,
    session_restore_container, set_animating_background, settle_adopted_tabs,
    setup_app_command_handlers, shortcut_switch_to, should_animate_essentials, should_close_window,
    should_have_workspaces, should_show_containers, should_show_tab_in_current_workspace,
    space_container_id, switch_if_needed, tabbox_children, tabbox_children_without_empty,
    tabs_in_containers, unload_all_other_workspaces, unload_workspace, unpinned_tabs_in_workspace,
    update_all_tabs_containers, update_padding_top_on_tabs, visible_tabs_found, workspace_element,
    workspace_enabled, workspace_has_icon, BookmarksInitOutcome, CliWorkspaceCandidate,
    EmptyTabCandidate, EmptyTabOptions, FixTabPositionsOutcome, GroupPositionResult,
    SessionStoreSpace, SessionTabData, SpaceContainers, TabMoveCandidate, TabPositionInput,
    TabPositionResult, TabSelectFacts, TabsInContainersChild, WorkspaceBookmarksCache,
    WorkspaceChangeOptions, WorkspaceIconInput, WorkspaceIdInput, WorkspaceTabFacts,
};
// `manager_getters::log` is deliberately NOT flat re-exported: the
// name collides with the common module's flat re-export (`log` from
// `pgo_training`, `src/zen/common/mod.rs:41`) and `zen/mod.rs`
// glob-re-exports both modules — a flat re-export would make the
// glob pair ambiguous (+1 warning vs the pinned baseline). Canonical
// path (B121 `handle_event` precedent):
// `zen::spaces::manager_getters::log`.
pub use media_queries::{is_mica, media_query, MediaQueryList, K_MICA_QUERY};
pub use overlay_math::{
    base_mix_at, mix_base, overlay_layers, solve_overlay_stop, K_BASE_GRADIENT_END,
    K_BASE_GRADIENT_START, K_GRADIENT_CHROMA, K_GRADIENT_HUE_EASE, K_GRADIENT_STOPS,
    K_OVERLAY_ANGLE, K_OVERLAY_END, K_OVERLAY_MAX_ALPHA, K_OVERLAY_REFERENCE_ASPECT,
    K_OVERLAY_START, K_OVERLAY_STRIPS,
};
pub use paint_pipeline::{
    can_be_transparent, color_stop, is_translucent, paint, paint_alpha, painted_stop,
};
// `picker_actions::invalidate` is deliberately NOT flat-re-exported: the
// name already exists in `zen::sync::model` (`model.rs:412`) and
// `zen/mod.rs` glob-re-exports both modules — a flat re-export would make
// the glob pair ambiguous (+1 warning vs the pinned baseline). Canonical
// path (B079 `store_path` precedent):
// `zen::spaces::picker_actions::invalidate`.
pub use picker_actions::{
    editing_workspace_id, handle_panel_close, handle_panel_open, invalidate_gradient_cache,
    open_theme_picker_for_workspace, recalculate_dots, workspace_being_edited,
    K_PANEL_OPEN_DELAY_MS,
};
pub use popup_listeners::{add_popup_listeners, PopupListenerRegistration, PopupListeners};
pub use scrollbox::{active_scrollbox, ActiveWorkspaceElement, Scrollbox};
pub use space_creation::{
    current_profile, elements_to_disable, on_profile_command, on_profile_popup_command,
    previous_workspace_id, set_current_profile, space_switch_duration, workspace_id,
};
// `space_element::handle_event` is deliberately NOT flat
// re-exported: the name collides with the boosts module's flat
// re-export (`handle_event` from `zap_overlay_ops`,
// `src/zen/boosts/mod.rs:63`) and `zen/mod.rs` glob-re-exports
// both modules — a flat re-export would make the glob pair
// ambiguous (+1 warning vs the pinned baseline). Canonical path
// (B079 `store_path` / B120-adjacent precedent):
// `zen::spaces::space_element::handle_event`.
pub use space_element::{
    active, add_event_listener, anchor_scroll_to_tab, can_offer_scroll_to_tab,
    check_pins_existence, clear_theme_styles, connected_callback, disconnected_callback,
    dispatch_event_from_scrollbox, follow_own_overflow, handle_popup_hidden,
    has_collapsed_pinned_tabs, has_pinned_tabs, hide_scroll_to_tab, inherited_attributes, markup,
    move_tab_to_button_markup, new_tab_button, offer_new_tab_paste_and_search, on_actions_command,
    on_gradient_cache_changed, on_indicator_rename_finished, on_key, on_selected_tab_visibility,
    open_move_tabs_to_workspace_panel, overflows, preview_clipboard, scroll_to_tab_button,
    set_active, setup_new_tab_paste_and_search, setup_scroll_to_selected_tab, show_scroll_to_tab,
    tab_pin_callback, unwatch_new_tab_paste_modifier, update_overflow,
    watch_new_tab_paste_modifier, watch_selected_tab, workspace_uuid, NewTabWatchListener,
    PasteAndSearchListener, PopupHiddenListener, ScrollToTabAnimOpts, ScrollToTabKeyframes,
    ScrollToTabListener, SpaceCustomEvent, SpaceEventEffect, SpaceEventSite, ThemeGradient,
    VisibilityEntry, MAX_CLIPBOARD_PREVIEW,
};
pub use space_icons::{active_index, WorkspaceButton};
pub use spaces_swipe::{
    apply_swipe_threshold, attach_workspace_swipe_gestures, decide_action,
    detach_workspace_swipe_gestures, is_gesture_active, SwipeAction, SwipeAllowedActions,
    SwipeGestureElementHandle, SwipeGestureHandlerHandle, SwipeStateFlag, SwipeThresholds,
};
pub use tab_switch::{
    switch_tab_if_needed, SwitchTab, SwitchTabDocumentGlobal, SwitchTabInput, SwitchTabResult,
};
pub use theme_structure::{
    color_to_rgb, fix_theme, get_most_dominant_color, get_primary_color, get_single_rgbcolor,
    get_theme, GradientColor, GradientColorValue, Theme, K_DEFAULT_TEXTURE,
};
// `theme_values::is_dark_mode` is deliberately NOT flat-re-exported: the
// name already exists in `zen::boosts::editor_ops` (a different original,
// `ZenBoostsEditor.mjs:66`, Q0449) and `zen/mod.rs` glob-re-exports
// both modules — a flat re-export would make the glob pair ambiguous
// (+1 warning vs the pinned baseline). Canonical path (B079 `store_path`
// precedent): `zen::spaces::theme_values::is_dark_mode`.
pub use theme_values::{
    color_harmonies, get_color_harmony_type, get_toolbar_modified_base,
    get_toolbar_modified_base_raw, themed_colors, underlay, ColorHarmony,
};
pub use wave_path::{interpolate_wave_path, parse_sine_path, WavePoint, K_WAVE_REFERENCE_Y};
pub use window_resize::{
    on_window_resize, ResizeEvent, ResizeIcon, ResizeIconWidth, ResizeInput, ResizeOverflow,
    ResizeResult,
};
pub use workspace::nsZenWorkspace;
pub use workspace_creation::{connected_move_callback, ElementMoveDisposition};

pub struct ZenSpaceManager {
    pub workspace_enabled: bool,
    pub active_workspace: Option<String>,
    pub workspace_icons: Vec<Icon>,
    pub _processing_resize: bool,
    pub _workspace_cache: Option<Vec<Workspace>>,
    pub _has_initialized_tabs_strip: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Workspace {
    pub uuid: String,
    pub container_tab_id: usize,
}

impl ZenSpaceManager {
    pub fn new() -> Self {
        Self {
            workspace_enabled: true,
            active_workspace: None,
            workspace_icons: Vec::new(),
            _processing_resize: false,
            _workspace_cache: None,
            _has_initialized_tabs_strip: false,
        }
    }

    pub fn get_default_container(&self) -> usize {
        if !self.workspace_enabled {
            return 0;
        }
        let workspaces = match &self._workspace_cache {
            Some(w) => w,
            None => return 0,
        };
        let active_workspace = match &self.active_workspace {
            Some(uuid) => uuid,
            None => return 0,
        };

        let workspace = workspaces.iter().find(|w| w.uuid == *active_workspace);
        match workspace {
            Some(w) => w.container_tab_id,
            None => 0,
        }
    }

    pub fn fix_tab_insert_location(&self, _tab: &str) {
        println!("Fixing tab insert location...");
        // Mocking tab attributes
        let has_essential = true;
        let is_pinned = false;

        if has_essential {
            println!("Inserting tab at end of essentials section");
        } else if is_pinned {
            println!("Inserting tab at end of pinned tabs container");
        }
    }

    pub fn update_overflowing_tabs(&self) {
        if !self._has_initialized_tabs_strip {
            return;
        }
        println!("Updating overflowing tabs status...");
        let current_workspace_strip_overflows = true; // Mocked

        if current_workspace_strip_overflows {
            println!("Setting overflow attribute on tab container");
        } else {
            println!("Removing overflow attribute from tab container");
        }
    }

    pub fn handle_tab_close_window(&self) {
        println!("Handling tab close window...");
        let close_window_with_empty = true; // Mocked
        if close_window_with_empty {
            println!("Executing cmd_closeWindow");
        }
    }
}

/// Clean-room `get activeWorkspace()`. Original
/// `src/zen/spaces/ZenSpaceManager.mjs:736` (Q2670): the raw
/// private-field read — no validation, no caching (the SETTER
/// Q2671 `:740` validates the uuid against the workspace list;
/// the getter does NOT). The struct field models the private
/// `#activeWorkspace`; `getWorkspaces`/`Services.prefs` are
/// setter-side seams. Details: FINDINGS (B122 citation repair,
/// B117 Q1214 precedent).
#[must_use]
pub fn active_workspace(manager: &ZenSpaceManager) -> Option<&str> {
    manager.active_workspace.as_deref()
}

/// Pure `document.getElementById` target for `activeWorkspaceElement`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkspaceElement {
    pub id: String,
    pub indicator: Option<WorkspaceIndicator>,
    pub tabs_container: Option<scrollbox::Scrollbox>,
}

/// Pure `activeWorkspaceElement.indicator`; no DOM.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkspaceIndicator {
    pub id: String,
}

impl WorkspaceIndicator {
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into() }
    }
}

impl WorkspaceElement {
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            indicator: None,
            tabs_container: None,
        }
    }

    #[must_use]
    pub fn with_tabs_container(
        id: impl Into<String>,
        tabs_container: scrollbox::Scrollbox,
    ) -> Self {
        Self {
            id: id.into(),
            indicator: None,
            tabs_container: Some(tabs_container),
        }
    }

    #[must_use]
    pub fn with_indicator(id: impl Into<String>, indicator: WorkspaceIndicator) -> Self {
        Self {
            id: id.into(),
            indicator: Some(indicator),
            tabs_container: None,
        }
    }
}

/// Clean-room `get activeWorkspaceElement()`. Original `ZenSpaceManager.mjs` `workspaceElement(activeWorkspace)`, `document.getElementById(workspaceId)`
/// details: FUNCTIONS.md (active_workspace_element).
#[must_use]
pub fn active_workspace_element<'a>(
    active_workspace: Option<&str>,
    workspace_elements: &'a [WorkspaceElement],
) -> Option<&'a WorkspaceElement> {
    let workspace_id = active_workspace?;
    workspace_elements
        .iter()
        .find(|element| element.id == workspace_id)
}

/// Clean-room `get activeWorkspaceIndicator()`. Original `ZenSpaceManager.mjs` `activeWorkspaceElement?.indicator`; no DOM/`querySelector`/`setAttribute`/`removeAttribute`
/// details: FUNCTIONS.md (active_workspace_indicator).
#[must_use]
pub fn active_workspace_indicator(
    active_workspace_element: Option<&WorkspaceElement>,
) -> Option<&WorkspaceIndicator> {
    active_workspace_element.and_then(|element| element.indicator.as_ref())
}

/// Clean-room `get activeWorkspaceStrip()`. Original `ZenSpaceManager.mjs`: if `!_hasInitializedTabsStrip`, `gBrowser.tabContainer.arrowScrollbox`
/// details: FUNCTIONS.md (active_workspace_strip).
#[must_use]
pub fn active_workspace_strip<'a>(
    has_initialized_tabs_strip: bool,
    active_workspace_element: Option<&'a WorkspaceElement>,
    fallback_arrow_scrollbox: &'a scrollbox::Scrollbox,
) -> Option<&'a scrollbox::Scrollbox> {
    if !has_initialized_tabs_strip {
        Some(fallback_arrow_scrollbox)
    } else {
        active_workspace_element.and_then(|element| element.tabs_container.as_ref())
    }
}
