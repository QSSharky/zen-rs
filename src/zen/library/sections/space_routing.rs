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

// --- Q1684: searchPlaceholderL10nId (ZenLibrarySpaceRoutingSection.mjs:72) ---

/// Clean-room port: the space-routing-section search-placeholder
/// l10n id (`get searchPlaceholderL10nId()`,
/// `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:72-74`,
/// Q1684 — size 3). ZERO-SEAM literal getter: the body IS the
/// literal «library-space-routing-search-placeholder» — port-owned
/// VERBATIM (probe L1); no host state, no arguments; PURE (probe
/// P-L). FAMILY: the FOURTH of the FOUR same-name placeholders
/// (boosts/downloads/media/search — their own binaries; probe L2
/// distinctness — the B168 lesson). The sections-level glob
/// re-export is NOT touched (the canonical name stays shadow-bound
/// to the boosts module — the B174 precedent); the full module
/// path is the reached one.
#[must_use]
pub fn search_placeholder_l10n_id() -> String {
    // JS: return "library-space-routing-search-placeholder";
    "library-space-routing-search-placeholder".to_string()
}

// --- Q1685: onSearchChanged (ZenLibrarySpaceRoutingSection.mjs:76) ---

/// Clean-room port: the space-routing-section search-changed handler
/// (`onSearchChanged()`,
/// `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:76-78`,
/// Q1685 — size 3): `this.requestUpdate();` — ONE render-schedule
/// dispatch, NO return value (probe P1). IDENTICAL SHAPE to the
/// boosts twin (Q1513 — its own binary; probe P1 twin); the
/// override of the base empty hook (Q1661). The `requestUpdate`
/// member belongs to the MozLitElement base (host-side); injected
/// as the seam (the B177 `on_download_changed` precedent).
pub fn on_search_changed(request_update: &dyn Fn()) {
    // JS: this.requestUpdate();
    request_update();
}

// --- B243: the route-form draft quintuplet (:229/:245/:251/:265/:273) ---

/// The port-side VERBATIM constants of the section (the B227
/// constant-port-own precedent): MOST_RECENT_SPACE (`:21`) and
/// PANEL_FADE_MS (`:20`) — the originals define them at the
/// module top; the ports own them (the tests pin the literal
/// values in the legs).
pub const MOST_RECENT_SPACE: &str = "most-recent-space";
pub const PANEL_FADE_MS: u64 = 300;

/// The port-side draft data contract (the B237 entry precedent):
/// `{ id: null, reference: "", matchType: "contains", openIn:
/// MOST_RECENT_SPACE }` — built port-side in start_new_route;
/// the edit_route spread copy is host-side (the route object
/// shape is NOT the draft shape — the manager Route has 3
/// fields; recorded).
pub struct Draft {
    /// `id: null` (`:231`).
    pub id: Option<u64>,
    /// `reference: ""` (`:232`).
    pub reference: String,
    /// `matchType: "contains"` (`:233`).
    pub match_type: String,
    /// `openIn: MOST_RECENT_SPACE` (`:234`).
    pub open_in: String,
}

// --- Q1696: startNewRoute (ZenLibrarySpaceRoutingSection.mjs:229) ---

/// Clean-room port: the new-route form opener (`#startNewRoute()`,
/// `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:229-237`,
/// Q1696 — size 10): THREE legs — the `#cancelDraftTimer()`
/// in-family leg via seam (Q1698 — the B233/B238 convention);
/// the draft write — the DATA-CONTRACT `{ id: null, reference:
/// "", matchType: "contains", openIn: MOST_RECENT_SPACE }` built
/// port-side (the B237 entry precedent; the constant port-owned —
/// the B227 precedent); `filtersOpen = true` — the w-seam leg
/// (the B240 precedent). Legs: 3 (probe b243_probe.js P2
/// witnesses). The leading-`#` convention is DROPPED (B171).
pub fn start_new_route(
    cancel_draft_timer: impl FnOnce(),
    write_draft: impl FnOnce(&Draft),
    write_filters_open: impl FnOnce(bool),
) {
    // JS: this.#cancelDraftTimer(); — the in-family Q1698 leg.
    cancel_draft_timer();
    // JS: this.draft = { id: null, reference: "", matchType:
    // "contains", openIn: MOST_RECENT_SPACE }; — the contract.
    write_draft(&Draft {
        id: None,
        reference: String::new(),
        match_type: "contains".to_string(),
        open_in: MOST_RECENT_SPACE.to_string(),
    });
    // JS: this.filtersOpen = true;
    write_filters_open(true);
}

// --- Q1697: editRoute (ZenLibrarySpaceRoutingSection.mjs:245) ---

/// Clean-room port: the saved-route form opener (`#editRoute(route)`,
/// `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:245-249`,
/// Q1697 — size 5, JSDoc `:239-244` "@param {object} route"):
/// THREE legs — the `#cancelDraftTimer()` in-family leg via
/// seam; the draft write — `{ ...route }` — the SPREAD COPY is
/// HOST-SIDE (the route object shape is NOT the draft shape —
/// the manager Route carries 3 fields, the draft 4; the route
/// rides the leg as an OPAQUE handle, the B238 precedent);
/// `filtersOpen = true` — the w-seam leg. Legs: 3 (probe
/// b243_probe.js P3 witnesses).
pub fn edit_route(
    route: u64,
    cancel_draft_timer: impl FnOnce(),
    write_draft_spread: impl FnOnce(u64),
    write_filters_open: impl FnOnce(bool),
) {
    // JS: this.#cancelDraftTimer(); — the in-family Q1698 leg.
    cancel_draft_timer();
    // JS: this.draft = { ...route }; — the spread copy host-side.
    write_draft_spread(route);
    // JS: this.filtersOpen = true;
    write_filters_open(true);
}

// --- Q1698: cancelDraftTimer (ZenLibrarySpaceRoutingSection.mjs:251) ---

/// Clean-room port: the draft-timer canceller (`#cancelDraftTimer()`,
/// `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:251-256`,
/// Q1698 — size 6): the `if (this.#draftTimer)` TRUTHINESS guard —
/// None mirrors null (falsy → 0 legs); a handle →
/// `clearTimeout(this.#draftTimer)` leg + `this.#draftTimer =
/// null` w-seam leg. EDGE recorded: the JS setTimeout ids start
/// at 1 — a Some(0) handle is TRUTHY in the port (present) while
/// the JS number 0 is falsy; the edge is unreachable host-side
/// (ids ≥ 1). Legs: 0 (null) / 2 (handle) (probe
/// b243_probe.js P1 witnesses).
pub fn cancel_draft_timer(
    draft_timer: Option<u64>,
    clear_timer: impl FnOnce(u64),
    nullify_timer: impl FnOnce(),
) {
    // JS: if (this.#draftTimer) { ... } — the truthiness guard.
    if let Some(handle) = draft_timer {
        // JS: clearTimeout(this.#draftTimer);
        clear_timer(handle);
        // JS: this.#draftTimer = null;
        nullify_timer();
    }
}

// --- Q1700: onEscape (ZenLibrarySpaceRoutingSection.mjs:265) ---

/// Clean-room port: the escape handler (`onEscape()`,
/// `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:265-271`,
/// Q1700 — size 7): the `!this.filtersOpen` guard → `return
/// false` (0 legs); else the `#closeForm()` in-family leg via
/// seam (Q1701) → `return true`. The filtersOpen field is a
/// PLAIN read riding the argument (the B236/B238 truthiness
/// family — undefined/null/false map to false host-side). Legs:
/// 0 (guard) / 1 (close_form); the RETURN carries the JS bool
/// (probe b243_probe.js P4 witnesses).
pub fn on_escape(filters_open: bool, close_form: impl FnOnce()) -> bool {
    // JS: if (!this.filtersOpen) { return false; }
    if !filters_open {
        return false;
    }
    // JS: this.#closeForm(); — the in-family Q1701 leg.
    close_form();
    // JS: return true;
    true
}

// --- Q1701: closeForm (ZenLibrarySpaceRoutingSection.mjs:273) ---

/// Clean-room port: the form closer (`#closeForm()`,
/// `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:273-281`,
/// Q1701 — size 9): TWO legs — `filtersOpen = false` w-seam; the
/// `setTimeout(() => {...}, PANEL_FADE_MS)` leg — the callback
/// body (`#draftTimer = null` + the conditional `draft = null`)
/// is HOST-SIDE async timing (the B239 convention); the handle
/// assignment `this.#draftTimer = <setTimeout result>` folds
/// into the timer seam (the host stores it — the cancel leg
/// reads it back). The delay PANEL_FADE_MS = 300 is port-owned
/// VERBATIM (the B227 precedent) and rides the seam. Legs: 2
/// (probe b243_probe.js P5 witnesses).
pub fn close_form(write_filters_open: impl FnOnce(bool), set_timer: impl FnOnce(u64)) {
    // JS: this.filtersOpen = false;
    write_filters_open(false);
    // JS: this.#draftTimer = setTimeout(() => { ... },
    // PANEL_FADE_MS); — the callback body host-side; the handle
    // assignment folds into the seam.
    set_timer(PANEL_FADE_MS);
}

// --- Q1704: removeRoute (ZenLibrarySpaceRoutingSection.mjs:319) ---

/// Clean-room port: the route remover (`#removeRoute(route)`,
/// `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:319-326`,
/// Q1704 — size 8): FOUR legs in order — the manager remove (the
/// host-extracted `route.id` parameter rides VERBATIM), the
/// saveRoutes leg (EXACTLY ONCE — probe R5), the GUARDED closeForm
/// leg (`this.draft?.id === route.id` — the `?.` chain RESOLVES
/// HOST-SIDE: None = the draft or its id absent; the comparison is
/// STRICT JS `===` — undefined never equals the string id, probe
/// R3; the in-family Q1701 `close_form` leg rides as a seam — the
/// consumer-ports-take-seams rule), and the load leg (ALWAYS last,
/// EXACTLY ONCE in both branches — the Q1688 `load` port rides as
/// a seam). The leading-`#` private marker DROPS in the Rust name
/// (the module convention — `load`/`space`/`close_form`). Legs:
/// 3 (guard) / 4 (match) (probe b316_probe.js R1-R8 witnesses).
pub fn remove_route(
    route_id: &str,
    draft_id: Option<&str>,
    manager_remove_route: impl FnOnce(&str),
    save_routes: impl FnOnce(),
    close_form: impl FnOnce(),
    load_routes: impl FnOnce(),
) {
    // JS: lazy.gZenSpaceRoutingManager.removeRoute(route.id);
    manager_remove_route(route_id);
    // JS: lazy.gZenSpaceRoutingManager.saveRoutes();
    save_routes();
    // JS: if (this.draft?.id === route.id) { — the STRICT === over
    //     the host-resolved draft id (None = undefined -> false).
    if draft_id == Some(route_id) {
        // JS: this.#closeForm(); — the in-family Q1701 leg.
        close_form();
    }
    // JS: this.#load(); — the Q1688 leg (ALWAYS, both branches).
    load_routes();
}

// --- Q1705: setDefaultExternal (ZenLibrarySpaceRoutingSection.mjs:331) ---

/// Clean-room port: the default-external setter
/// (`#setDefaultExternal(routeType)`,
/// `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:331-335`,
/// Q1705 — size 5): THREE legs in order, NO guards — the manager
/// default-external leg (the `routeType` parameter rides VERBATIM,
/// probe S2/S6), the saveRoutes leg (EXACTLY ONCE — probe S4; the
/// SHARED flow with the Q1704 removeRoute pair — both mutate the
/// manager then save), and the requestUpdate leg (the Lit re-render
/// request — always last). Legs: 3 (probe b316_probe.js S1-S6
/// witnesses).
pub fn set_default_external(
    route_type: &str,
    set_default_external_route: impl FnOnce(&str),
    save_routes: impl FnOnce(),
    request_update: impl FnOnce(),
) {
    // JS: lazy.gZenSpaceRoutingManager.setDefaultExternalRoute(routeType);
    set_default_external_route(route_type);
    // JS: lazy.gZenSpaceRoutingManager.saveRoutes();
    save_routes();
    // JS: this.requestUpdate();
    request_update();
}
