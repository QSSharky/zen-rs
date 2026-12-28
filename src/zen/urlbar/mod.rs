// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub mod lib;
pub mod results_learner;
pub mod site_data_panel;
pub mod tests;
pub mod ub_sidebar_provider;
pub mod urlbar_close;
pub mod urlbar_providers;

pub use lib::ZenUrlbarController;
pub use results_learner::{
    database, get_deprioritize_index, record_execution, should_prioritize,
    sort_commands_by_priority, DEPRIORITIZE_MAX, PRIORITIZE_MAX,
};
pub use site_data_panel::{
    can_copy_url, check_if_tab_is_boosted, current_page_is_bookmarked, get_current_domain,
    get_permission_state_label_id, init_extensions_panel, init_unified_panel, open_get_addons,
    prepare_panel, reset_site_options_list, set_addons_overflow, update_copy_url_button,
    update_site_boost, BoostStateUpdate, CopyUrlButtonEffects, ExtensionsPanelInitUpdate,
};
// NOTE — B210: site_data_panel::observe (Q3047) is NOT flat re-exported:
// the canonical name `observe` is ALREADY carried by NINE zen ports
// (the share_dialog/parent_ops NOTE precedents — boosts/mod.rs B245);
// the canonical path is zen::urlbar::site_data_panel::observe.
// NOTE — B213: site_data_panel::handle_event (Q3078) is NOT flat
// re-exported: the canonical name `handle_event` is ALREADY carried by
// SIX zen-glob ports (spaces/space_element.rs, boosts/zap_overlay_ops.rs,
// boosts/selector_ops.rs, window_drag/actors/child.rs,
// folders/tab_event_handlers.rs, live_folders/manager_ops.rs — the
// B148 folders NOTE precedent listed three of them; the set GREW);
// the canonical path is zen::urlbar::site_data_panel::handle_event.
// NOTE — B263: ub_sidebar_provider::name (Q3110) is NOT flat
// re-exported: the canonical name `name` is ALREADY carried by
// urlbar_providers::name (B348, Q3082 — the flat list below); the
// canonical path is zen::urlbar::ub_sidebar_provider::name (the
// B348 collision-resolution deferral FULFILLED — the audit's R4a
// import-path affinity disambiguates the two counterparts; the
// B210/B213 NOTE precedent).
pub use ub_sidebar_provider::{
    is_active, score, sidebar_provider_type, start_query, SidebarQueryContext, SidebarQueryToken,
};
pub use urlbar_close::{
    clear_session_data, handle_urlbar_close, UrlbarCloseInput, UrlbarCloseUpdate, UrlbarSessionData,
};
pub use urlbar_providers::{
    add_data_to_lazy, calculate_fuzzy_score, format_value_sync, get_priority, get_view_update,
    label_for, name, on_search_session_end, payload_and_simple_highlights,
    register_zen_urlbar_providers, AttrValue, HighlightLeg, PayloadAndSimpleHighlights,
    PayloadValue, SearchSessionEndDetails, ViewPart, ViewUpdate, ViewUpdatePayload,
    HIGHLIGHT_TYPED, MAX_TEXT_LENGTH,
};
