// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub mod lib;
pub mod results_learner;
pub mod site_data_panel;
pub mod tests;
pub mod urlbar_close;
pub mod urlbar_providers;

pub use lib::ZenUrlbarController;
pub use results_learner::{
    database, get_deprioritize_index, should_prioritize, sort_commands_by_priority,
};
pub use site_data_panel::{
    can_copy_url, check_if_tab_is_boosted, get_current_domain, init_extensions_panel,
    init_unified_panel, reset_site_options_list, update_copy_url_button, update_site_boost,
    BoostStateUpdate, CopyUrlButtonEffects, ExtensionsPanelInitUpdate,
};
// NOTE — B210: site_data_panel::observe (Q3047) is NOT flat re-exported:
// the canonical name `observe` is ALREADY carried by NINE zen ports
// (the share_dialog/parent_ops NOTE precedents — boosts/mod.rs B245);
// the canonical path is zen::urlbar::site_data_panel::observe.
pub use urlbar_close::{handle_urlbar_close, UrlbarCloseInput, UrlbarCloseUpdate};
pub use urlbar_providers::{
    add_data_to_lazy, calculate_fuzzy_score, format_value_sync, get_priority, get_view_update,
    label_for, name, register_zen_urlbar_providers, AttrValue, ViewPart, ViewUpdate,
    ViewUpdatePayload,
};
