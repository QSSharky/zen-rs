// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use crate::zen::space_routing::lib::{Route, ZenSpaceRoutingManager};

pub struct ZenLibrarySpaceRoutingSection {
    pub id: String,
    pub label: String,
}

impl ZenLibrarySpaceRoutingSection {
    pub fn new() -> Self {
        Self {
            id: "space_routing".to_string(),
            label: "library-space-routing-section-title".to_string(),
        }
    }

    pub fn render(&self, library: &crate::zen::library::ZenLibrary) -> String {
        format!("<zen-library-space-routing-section data-section=\"{}\" .library=\"{}\"></zen-library-space-routing-section>", self.id, library.id)
    }
}

/// Clean-room port: Minimal carrier for the workspace members this module's positions observe: the routing section reads exactly `uuid` (the strict match of (Q1660)
/// details: archive/FUNCTIONS_modules_B043.md.
pub struct RoutingSpaceParts {
    /// Observed member `uuid` — the workspace identity matched strictly
    /// against a route's `openIn` destination (`:106`).
    pub uuid: String,
    /// Observed member `name` — the display name (`:115`, `:199`,
    /// `:461`); `Option` because the original's nullish chain reads it
    /// and the carrier must represent nullish input.
    pub name: Option<String>,
}

/// Clean-room port of the private route reload (`:91-93`, Q1659): the original assigns the reactive `routes` state (`:45`, initialised `[]`
/// details: archive/FUNCTIONS_modules_B043.md.
pub fn load(routes: &mut Vec<Route>, manager: &ZenSpaceRoutingManager) {
    *routes = manager.get_all_routes();
}

/// Clean-room port of the private space lookup (`:105-107`, Q1661): the original returns
/// details: archive/FUNCTIONS_modules_B043.md.
pub fn space<'a>(open_in: &str, spaces: &'a [RoutingSpaceParts]) -> Option<&'a RoutingSpaceParts> {
    spaces.iter().find(|candidate| candidate.uuid == open_in)
}

/// Clean-room port of the private space-name lookup (`:114-116`, Q1662): the original returns `this.space(openIn)?.name ?? ""` — the
/// details: archive/FUNCTIONS_modules_B043.md.
pub fn space_name(open_in: &str, spaces: &[RoutingSpaceParts]) -> String {
    space(open_in, spaces)
        .and_then(|candidate| candidate.name.clone())
        .unwrap_or_default()
}
