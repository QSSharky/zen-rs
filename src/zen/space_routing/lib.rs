// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Route {
    pub id: String,
    pub match_type: String,
    pub reference: String,
}

pub struct ZenSpaceRoutingManager {
    routes: Vec<Route>,
    default_route_external: String,
}

impl ZenSpaceRoutingManager {
    pub fn new() -> Self {
        Self {
            routes: Vec::new(),
            default_route_external: "LITTLE_WINDOW_ROUTE".to_string(),
        }
    }

    pub fn get_all_routes(&self) -> Vec<Route> {
        self.routes.clone()
    }

    pub fn update_route(&mut self, route: Route) {
        if let Some(idx) = self.routes.iter().position(|r| r.id == route.id) {
            self.routes[idx] = route;
        }
    }

    pub fn create_new_route(&mut self) -> Route {
        let new_route = Route {
            id: "".to_string(),
            match_type: "".to_string(),
            reference: "".to_string(),
        };
        self.routes.push(new_route.clone());
        new_route
    }

    pub fn remove_route(&mut self, id: &str) {
        if let Some(idx) = self.routes.iter().position(|r| r.id == id) {
            self.routes.remove(idx);
        }
    }

    pub fn get_default_external_route(&self) -> String {
        self.default_route_external.clone()
    }

    pub fn set_default_external_route(&mut self, route_type: String) {
        self.default_route_external = route_type;
    }

    pub fn add_route_for_selected(&mut self, _selected_tabs: Vec<String>, _parent_window: &str) {
        let mut new_route = self.create_new_route();
        if _selected_tabs.len() == 1 {
            new_route.match_type = "contains".to_string();
            new_route.reference = _selected_tabs[0].clone();
        } else {
            new_route.match_type = "regex".to_string();
            new_route.reference = format!("({})", _selected_tabs.join("|"));
        }
        self.update_route(new_route);
    }

    pub fn save_routes(&mut self) {
        self.routes.retain(|r| !r.reference.trim().is_empty());
    }
}

/// Clean-room port of the public
/// `takesExternalUrisWithoutWindow` getter
/// (`ZenSpaceRoutingManager.sys.mjs:426-428`, Q2360).
///
/// Original observation:
/// ```js
/// get takesExternalUrisWithoutWindow() {
///     return true;
/// }
/// ```
/// No JSDoc on the getter itself (the neighboring
/// `handleExternalUri` method at `:409-424` carries JSDoc at
/// `:401-408` — a separate method, not ported here). Public
/// getter of class `nsZenSpaceRoutingManager` (`:19`;
/// singleton `gZenSpaceRoutingManager = new
/// nsZenSpaceRoutingManager()`, `:888`). Constant capability
/// flag: the body returns `true` verbatim — "this manager
/// takes external URIs without a window". Consumers (3, all
/// host-side): the patched Gecko command-line handler
/// (`BrowserContentHandler-sys-mjs.patch:117` — gate
/// `!forcePrivate && !forceAllowDataURI &&
/// lazy.gZenSpaceRoutingManager.takesExternalUrisWithoutWindow`
/// hands URIs to `openExternalUrisAfterStartup` instead of
/// opening a default window; `:142` — collects
/// `zenExternalURIs` entries), and the xpcshell test
/// (`browser_little_window_external_links.js:55` —
/// `ok(gZenSpaceRoutingManager.takesExternalUrisWithoutWindow,
/// ...)`). Constant-return shape precedent: B057
/// `window_type` (constant returned verbatim, no seam).
/// Sibling getter (observed only): `#storePath` (`:882`).
/// No DOM, no FFI, no unsafe, no panic. Queue note:
/// canonical name `takesExternalUrisWithoutWindow` covers 1
/// original position (Q2360).
#[must_use]
pub fn takes_external_uris_without_window() -> bool {
    true
}
