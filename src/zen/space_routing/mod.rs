// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub mod lib;
pub mod route_for_selected;
pub mod tests;

pub use lib::takes_external_uris_without_window;
pub use lib::ZenSpaceRoutingManager;
pub use route_for_selected::{
    add_route_for_selected, AddRouteForSelectedInput, AddRouteForSelectedUpdate,
};
