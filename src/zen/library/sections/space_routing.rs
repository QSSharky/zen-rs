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

/// Minimal carrier for the workspace members this module's positions
/// observe: the routing section reads exactly `uuid` (the strict match of
/// the private space lookup, `:106`) and `name` (the private space-name
/// lookup, `:115`; also interpolated at `:199` and `:461`), and nothing
/// else of the objects `window.gZenWorkspaces.getWorkspaces()` yields
/// (`:97` — the getter is its own queue row, Q1660, pending, and is not
/// ported here; no window semantics are fabricated). `name` is
/// `Option<String>` because the original reads it through the nullish
/// chain `?.name ?? ""` (`:115`): both nullish layers — no matching
/// space, and a found space whose name is nullish — collapse to the
/// empty string, so the carrier must be able to represent nullish input.
/// Mirrors the minimal-carrier convention of `VisitKeyParts` (B040/B041)
/// and `BoostKeyParts` (B040).
pub struct RoutingSpaceParts {
    /// Observed member `uuid` — the workspace identity matched strictly
    /// against a route's `openIn` destination (`:106`).
    pub uuid: String,
    /// Observed member `name` — the display name (`:115`, `:199`,
    /// `:461`); `Option` because the original's nullish chain reads it
    /// and the carrier must represent nullish input.
    pub name: Option<String>,
}

/// Clean-room port of the private route reload (`:91-93`, Q1659): the
/// original assigns the reactive `routes` state (`:45`, initialised `[]`
/// at `:51`) to `lazy.gZenSpaceRoutingManager.getAllRoutes()` — a
/// wholesale replacement with the manager's fresh snapshot. The
/// dependency is ported AS-IS: `ZenSpaceRoutingManager`
/// (`src/zen/space_routing/lib.rs`) whose `get_all_routes` clones the
/// internal `Vec<Route>` — a real carrier, not a fabricated seam.
///
/// Carrier: the section's `routes` state, passed as `&mut Vec<Route>`.
/// Assignment semantics are pinned: the previous contents are replaced
/// whole (never merged, never appended to); a stale local mutation is
/// discarded by the next call, which re-snapshots from the manager.
///
/// Consumers: `:62` (connectedCallback), `:83` (onShown), `:88`
/// (onLibraryOpened), `:313` (after a draft save), `:325` (after a
/// route removal) — every call site re-snapshots after a lifecycle or
/// mutation event.
///
/// Family: the queue holds exactly one row with this name (Q1659, the
/// verified rank-1 head); no sisters to flip.
pub fn load(routes: &mut Vec<Route>, manager: &ZenSpaceRoutingManager) {
    *routes = manager.get_all_routes();
}

/// Clean-room port of the private space lookup (`:105-107`, Q1661): the
/// original returns `this.#spaces.find(candidate => candidate.uuid ===
/// openIn) ?? null` — the first workspace whose `uuid` equals the
/// route's `openIn` destination under strict equality, else null (JSDoc
/// `:100-104`: "The space it stands for, null for the one that is no
/// space of its own"). The `#spaces` source
/// (`window.gZenWorkspaces.getWorkspaces()`, `:97`) is unported
/// (window/DOM; Q1660 is its own queue row), so the seam is the carrier
/// slice the caller supplies — exactly what the getter would yield.
///
/// The trailing `?? null` collapses into `None`: JS `find` yields
/// `undefined` on no match and `??` maps it to `null`; both absent
/// values are indistinguishable to the consumers (`:128` and `:455`
/// test truthiness only), so `Option::None` is the faithful model.
///
/// Equality is strict — no trimming, no case folding; duplicate uuids
/// resolve first-wins (Array.prototype.find order).
///
/// Consumers: `:128` (destination icon rendering) and `:455` (space
/// picker label). Family: the queue holds exactly one row with this
/// name (Q1661); the getter row `spaces` (Q1660) is a different name
/// and stays untouched.
pub fn space<'a>(open_in: &str, spaces: &'a [RoutingSpaceParts]) -> Option<&'a RoutingSpaceParts> {
    spaces.iter().find(|candidate| candidate.uuid == open_in)
}

/// Clean-room port of the private space-name lookup (`:114-116`,
/// Q1662): the original returns `this.#space(openIn)?.name ?? ""` — the
/// name of the space a destination stands for, the empty string for one
/// that is not a space of its own (JSDoc `:109-113`). Delegates to the
/// space lookup above (same seam, same strict-equality first-wins
/// order), then collapses both nullish layers into the empty string: no
/// matching space, and a found space whose name is nullish, both yield
/// `""`. The empty-string fallback is the original's verbatim contract
/// — never null, never a placeholder.
///
/// Consumers: `:495` (the search filter — lowercased substring match)
/// and `:522` (route row label). The filter consumer shows the
/// fallback is load-bearing: a route whose destination is not a space
/// matches on its reference alone.
///
/// Family: the queue holds exactly one row with this name (Q1662).
pub fn space_name(open_in: &str, spaces: &[RoutingSpaceParts]) -> String {
    space(open_in, spaces)
        .and_then(|candidate| candidate.name.clone())
        .unwrap_or_default()
}
