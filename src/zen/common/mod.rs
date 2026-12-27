// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub mod actions;
pub mod actual_window_buttons;
pub mod content_handler;
pub mod delayed_startup;
pub mod dom_features;
pub mod emoji_ops;
pub mod event_listeners;
pub mod initialized_promise;
pub mod multi_window;
pub mod pgo_training;
pub mod popup_tracking;
pub mod progress_bar;
pub mod spring_ops;
pub mod startup_delegates;
pub mod tabs_toolbar;
pub mod tests;
pub mod theme_modifier;
pub mod toast_delegates;
pub mod toast_manager;
pub mod ui_migration;
pub mod ui_migration_set;
pub mod ui_text;
pub mod urlbar_delegates;
pub mod vertical_tabs_manager;
pub mod watermark;
pub mod welcome_gate;
pub mod zen_startup;

pub use actions::{UrlInfo, ZenCommonActions};
pub use actual_window_buttons::{
    actual_window_buttons, WindowButtons, ACTUAL_WINDOW_BUTTONS_OVERFLOWS,
    NAV_BAR_TITLEBAR_BUTTONBOX_CONTAINER_SELECTOR, TITLEBAR_BUTTONBOX_CONTAINER_SELECTOR,
};
pub use content_handler::{
    action_for_event, get_target_from_event, link_data, modifiers_match, on_keydown, on_mousedown,
    send_click_data_to_parent, ClickRect, ClickTarget, CloseGlancePayload, ContentHandlerLink,
    EventModifiers, MouseDownFacts, MouseDownState, RecordLinkClickDataPayload,
};
pub use delayed_startup::{delayed_startup_finished, observe, stop_observing_delayed_startup};
pub use dom_features::{ZenDOMOperatedFeature, ZenPreloadedFeature};
pub use emoji_ops::{
    clear_emojis, emoji_list, filter, get_svgurl, search_input, select_emoji, set_allow_none,
    svg_list, EmojiPanel, EmojiPickerState, SelectEmojiState,
};
pub use event_listeners::{add_event_listener, add_listener, EventListener, EventListenerOptions};
pub use initialized_promise::{
    promise_initialized, InitializedPromise, InitializedResolve, InitializedResolvers,
};
// (NOTE — B172: `init` (Q0754) is NOT re-exported at the common
// level — the glance module already exports a same-named free
// function (a DIFFERENT unit) and a level re-export would fire the
// ambiguous glob warning at the zen level (the B167 lesson). The
// Q0754 port is reached via the full module path
// `common::initialized_promise::init` — exactly what the test
// binary and the audit attribution use.)
pub use multi_window::{
    browsers, current_operating_system, for_each_window_sync, WindowCarrier, ZenMultiWindowFeature,
};
// (NOTE — B170: `current_browser` is NOT re-exported at the common
// level — the glance module already exports a same-named function
// (a DIFFERENT unit) and a level re-export would fire the
// ambiguous glob warning (the B167 lesson). The Q0729 port is
// reached via the full module path `common::multi_window::
// current_browser` — exactly what the test binary and the audit
// attribution use. `browsers` (Q0728) is collision-free and IS
// re-exported.)
pub use pgo_training::{
    accent, boost, clear_boost, command, enter_compact_mode, leave_compact_mode, log, now, page,
    toggle_compact_mode, top_browsing_context, training_pages, ZenBoostsState, BOOST_ACCENTS,
    PGO_LOG_PREFIX,
};
pub use popup_tracking::{
    add_popup_tracking_attribute, remove_popup_tracking_attribute, PopupElement,
};
pub use progress_bar::{on_location_change, on_state_change, WebProgress};
// B369: map (Q0790 — the animateSpring nested lerp callback) lives
// in spring_ops but is NOT common-level re-exported — a `map` is
// already re-exported from folders (callbacks_ops Q1146) via the
// zen glob; module-path access only, the B161/B145/B150 precedent.
pub use spring_ops::{
    animate_spring, spring_progress, spring_visual_duration, AnimatedElement, SpringAnimateParams,
    SpringProgressFull, SpringProgressSample,
};
pub use startup_delegates::{
    create_update_animation, play_window_sweep_animation, SweepAnimationPromise,
    UpdateAnimationPromise,
};
pub use tabs_toolbar::{
    update_tabs_toolbar, TabsToolbarInput, TabsToolbarUpdate, FLOATING_URLBAR_MAX_WIDTH,
    FLOATING_URLBAR_MIN_HEIGHT,
};
pub use theme_modifier::{element_separation, ZEN_MAX_ELEMENT_SEPARATION};
pub use toast_delegates::{hide_toast, show_toast, ToastShowOptions, ToastShowPromise};
pub use toast_manager::{
    clear_timer, hide, schedule_hide, toast_container, TimerHandle, ToastHideCallback,
    ToastTimeoutStore,
};
pub use ui_migration::{clear_variables, MIGRATION_VERSION};
// (NOTE — B173: `migration_version` (Q0916 getter — `ui_migration`)
// AND the Q0917 setter (`ui_migration_set`) are NOT re-exported at
// the common level — the TWO accessor directions carry the SAME
// canonical name in TWO modules (the audit name-match contract +
// the B169 colliding-name precedent); a level re-export would be
// ambiguous. Both ports are reached via the full module paths
// `common::ui_migration::migration_version` /
// `common::ui_migration_set::migration_version` — exactly what the
// test binaries and the audit attribution use.)
// (NOTE — B378: `create_valid_xultext` (Q0820) is collision-free
// and IS re-exported at the common level — unlike `migration_version`
// above, its canonical name is unique across the repo. NAMING QUIRK:
// the audit `canonical_name("createValidXULText")` = `create_valid_xultext`
// (the `([a-z0-9])([A-Z])` split does NOT break the XUL+Text acronym
// boundary — L→T are both upper — so «XULText» stays «xultext»; the
// port name mirrors that canonical form, NOT the prettier
// `create_valid_xul_text`).)
pub use ui_text::create_valid_xultext;
pub use urlbar_delegates::{
    clipboard_for_new_tab, enable_commands_mode, generate_uuidv4, get_open_uilink_where,
    handle_new_tab, is_owner, matches_close_token, new_tab_button_wants_clipboard, on_urlbar_close,
    on_urlbar_open, revert_urlbar, CloseToken, CommandsModeEvent, MozBrowser, NewTabArgs,
    NewTabEvent, UrlbarClosedEvent,
};
// (NOTE — B171: `update` (Q0823) is NOT re-exported at the common
// level — the about module already exports a same-named free
// function (a DIFFERENT unit) and a level re-export would fire the
// ambiguous glob warning at the zen level (the B167 lesson). The
// Q0823 port is reached via the full module path
// `common::urlbar_delegates::update` — exactly what the test binary
// and the audit attribution use. `is_owner`/`generate_uuidv4` are
// collision-free and ARE re-exported.)
pub use vertical_tabs_manager::{
    initialize_preferences, navigator_toolbox, rebuild_areas, rebuild_urlbar_menus, toggle_expand,
    toggle_tabs_on_right, NavToolbox, URLBar,
};
pub use watermark::{close_watermark, open_watermark, should_use_watermark};
pub use welcome_gate::{
    check_for_welcome_page, WELCOME_SCREEN_ALWAYS_SHOW_PREF, WELCOME_SCREEN_SEEN_PREF,
};
pub use zen_startup::{zen_init_browser_layout, NAVBAR_ITEMS, NEW_CONTAINER_ID};
