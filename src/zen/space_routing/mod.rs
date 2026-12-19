// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub mod lib;
pub mod route_for_selected;
pub mod routing_callbacks;
pub mod routing_ops;
pub mod routing_predicates;
pub mod tests;

pub use lib::takes_external_uris_without_window;
pub use lib::ZenSpaceRoutingManager;
pub use route_for_selected::{
    add_route_for_selected, AddRouteForSelectedInput, AddRouteForSelectedUpdate,
};
pub use routing_callbacks::{
    on_add_selected_to_routing, on_after_add_tab, on_before_add_tab, route_startup_tab,
    should_defer_tab_selection, should_redirect_navigation, update_tab_close_count_state,
    OnBeforeAddTabResult, WorkspaceRouteTarget,
};
pub use routing_ops::{
    get_empty_route, get_route, is_route_matching, normalize_url, open_space_routing_settings,
    route_uri, RouteRecord,
};
pub use routing_predicates::{
    is_displaying_workspace, is_space_route, should_skip_processing, should_use_route_container,
    SkipProcessingProbe, UserContextIdState, WorkspacesProbe, SKIP_TYPE_NONE,
    SKIP_TYPE_RESTORED_TAB, SKIP_TYPE_SKIPPED_TAB,
};
