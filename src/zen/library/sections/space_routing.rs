// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use crate::zen::library::sections::downloads::RenderNode;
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

// --- Q1702: draftIsValid (ZenLibrarySpaceRoutingSection.mjs:287) ---

/// Clean-room port: the draft validator getter (`#draftIsValid()` —
/// `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:287-301`,
/// Q1702 — size 15): the THREE-step validity chain — (1) the
/// `this.draft?.reference.trim()` read: the `?.` chain RESOLVES as
/// the Option carrier (None = the draft absent — JS undefined is
/// falsy → FALSE without ANY further read); (2) the trim-guard —
/// an EMPTY (or whitespace-only — the Rust `trim` == the JS
/// `String.prototype.trim` whitespace family) reference is falsy →
/// FALSE; (3) the matchType branch — anything but the VERBATIM
/// "regex" literal answers TRUE (the RegExp is NEVER constructed);
/// only "regex" reaches the try/catch — the construction rides as
/// a Result seam (the welcome_ops.rs try/catch precedent — the
/// host-side closure does `new RegExp`; the port mirrors OK → true
/// / Err → false). QUIRKS (probe b318_probe.js 23/23 — Node v24
/// host-language reimplementation): the null draft skips the
/// regex leg (probe V1); the empty/whitespace reference skips it
/// too (V2/V3); the non-regex matchType short-circuits TRUE
/// (V4); the pattern rides TRIMMED into the construction (V7);
/// the construction fires EXACTLY ONCE and only on the regex
/// branch (V5). Legs: 0-1 (the guard path) / 2 (the regex path)
/// (probe V1-V8 witnesses).
pub fn draft_is_valid(
    draft: Option<&Draft>,
    regex_construct: impl FnOnce(&str) -> Result<(), String>,
) -> bool {
    // JS: const reference = this.draft?.reference.trim(); — the
    //     `?.` chain: None (the draft absent) -> undefined -> falsy.
    let (reference, match_type) = match draft {
        None => return false,
        Some(d) => (d.reference.trim(), d.match_type.as_str()),
    };
    // JS: if (!reference) { return false; }
    if reference.is_empty() {
        return false;
    }
    // JS: if (this.draft.matchType !== "regex") { return true; }
    if match_type != "regex" {
        return true;
    }
    // JS: try { void new RegExp(reference); return true; }
    //     catch { return false; } — the construction host-side.
    match regex_construct(reference) {
        Ok(()) => true,
        Err(_) => false,
    }
}

// --- Q1703: saveDraft (ZenLibrarySpaceRoutingSection.mjs:303) ---

/// Clean-room port: the draft saver (`#saveDraft()`,
/// `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:303-314`,
/// Q1703 — size 12): the guard + the FIVE-leg tail — (0) the
/// `!this.#draftIsValid` guard: the in-family Q1702 getter rides
/// as a seam (consumer-ports-take-seams — the host wires it);
/// invalid → ZERO legs (early return); (1) the `??` COALESCENCE on
/// the id — `this.draft.id ?? manager.createNewRoute().id`: None
/// (JS null — NOT 0: `??` fires ONLY on null/undefined, so a
/// Some(0) id rides VERBATIM) → the create leg fires and its
/// result is the id; (2) the spread route build — `{ ...this.draft,
/// id, reference: this.draft.reference.trim() }`: the matchType +
/// openIn fields ride VERBATIM (the spread copy), the reference is
/// REPLACED by the trimmed one (the override key wins); (3) the
/// updateRoute leg; (4) the saveRoutes leg (EXACTLY ONCE);
/// (5) the `#closeForm()` in-family Q1701 leg + (6) the `#load()`
/// Q1688 leg — both via seams, both ALWAYS on the valid path, in
/// that order. QUIRKS (probe b318_probe.js 23/23): the guard path
/// runs NO legs (probe S1); the present id skips the create leg
/// (S2); the null id fires it EXACTLY ONCE (S3); the trimmed
/// reference replaces the raw one (S4); the order is
/// update -> save -> close -> load (S6). Legs: 0 (guard) / 4-5
/// (valid path) (probe S1-S8 witnesses).
#[allow(clippy::too_many_arguments)]
pub fn save_draft(
    draft: &Draft,
    draft_valid: impl FnOnce() -> bool,
    create_new_route: impl FnOnce() -> u64,
    update_route: impl FnOnce(u64, &str, &str, &str),
    save_routes: impl FnOnce(),
    close_form: impl FnOnce(),
    load_routes: impl FnOnce(),
) {
    // JS: if (!this.#draftIsValid) { return; } — the in-family
    //     Q1702 getter via seam (the host wires it).
    if !draft_valid() {
        return;
    }
    // JS: const id = this.draft.id ?? manager.createNewRoute().id;
    //     — the `??` COALESCENCE: ONLY null/undefined fire the
    //     create leg (a Some(0) id rides VERBATIM).
    let id = match draft.id {
        Some(id) => id,
        None => create_new_route(),
    };
    // JS: const route = { ...this.draft, id,
    //     reference: this.draft.reference.trim() }; — the spread
    //     copies matchType + openIn VERBATIM; the reference
    //     override REPLACES with the trimmed value.
    let reference = draft.reference.trim();
    // JS: manager.updateRoute(route);
    update_route(id, &draft.match_type, reference, &draft.open_in);
    // JS: manager.saveRoutes();
    save_routes();
    // JS: this.#closeForm(); — the in-family Q1701 leg.
    close_form();
    // JS: this.#load(); — the Q1688 leg.
    load_routes();
}
// --- Q1692: renderDestinationIcon (ZenLibrarySpaceRoutingSection.mjs:127-137) ---

/// Clean-room port: the destination icon template
/// (`#renderDestinationIcon(openIn)`,
/// `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:127-137`,
/// Q1692 — size 10, SYNC, PRIVATE): the `&&` short-circuit (no space ->
/// the space_icon leg does NOT fire), the `!icon` guard (the empty
/// string is FALSY — the B236 truthiness family; lit nothing ->
/// `Option::None`, the B344 Option-wrapped precedent) and the
/// `endsWith(".svg")` branch (img src vs span+Text). The leg is the
/// Q1693 seam (the window.gZenWorkspaces host-global —
/// workspaceHasIcon/getWorkspaceIcon). Probe b266_probe.js G1-G5.
pub fn render_destination_icon(
    open_in: &str,
    spaces: &[RoutingSpaceParts],
    space_icon: impl Fn(&RoutingSpaceParts) -> String,
) -> Option<RenderNode> {
    // JS: const space = this.#space(openIn); — the in-module Q1661 leg.
    let space = space(open_in, spaces);
    // JS: const icon = space && this.#spaceIcon(space); — the &&
    // short-circuit: None -> the leg is NOT called (pin 1).
    let icon: Option<String> = space.map(space_icon);
    // JS: if (!icon) return nothing; — "" is FALSY; lit nothing -> None.
    let icon = icon.filter(|value| !value.is_empty())?;
    // JS: return icon.endsWith(".svg")
    //   ? html`<img src=${icon} alt="" />`
    //   : html`<span class="zen-library-routing-space-icon">${icon}</span>`;
    if icon.ends_with(".svg") {
        Some(RenderNode::Element {
            tag: "img",
            attrs: vec![("src", icon), ("alt", String::new())],
            children: vec![],
        })
    } else {
        Some(RenderNode::Element {
            tag: "span",
            attrs: vec![("class", "zen-library-routing-space-icon".to_string())],
            children: vec![RenderNode::Text(icon)],
        })
    }
}

// --- Q1706: renderTopButton (ZenLibrarySpaceRoutingSection.mjs:339-351) ---

/// The recorded @click binding of the top button — the host wires the
/// DONE start_new_route port (Q1696 — its three legs: the
/// cancel_draft_timer seam + the Draft contract + the
/// write_filters_open w-seam). The B243 recorded-call precedent
/// (search.rs FilterClickBinding Q1671).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RoutingClickBinding {
    StartNewRoute,
}

/// The port-owned descriptor (the decision-6 shape — the sibling
/// search.rs TopButtonRender Q1672): the static template + the click
/// marker. Probe b266_probe.js G6-G12.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoutingTopButtonRender {
    /// The button tree (button.zen-library-filter-button + img + span).
    pub node: RenderNode,
    /// The recorded @click marker.
    pub click: RoutingClickBinding,
}

/// Clean-room port: the static top-button template (`renderTopButton()`,
/// `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:339-351`,
/// Q1706 — size 12, SYNC, PUBLIC). The literals VERBATIM: the plus.svg
/// src, draggable="false" (the STRING — the TB3 Q1672 precedent), the
/// l10n id; the children order [img, span] (the B343 rule — the
/// template whitespace is NOT modelled).
pub fn render_top_button() -> RoutingTopButtonRender {
    RoutingTopButtonRender {
        node: RenderNode::Element {
            tag: "button",
            attrs: vec![("class", "zen-library-filter-button".to_string())],
            children: vec![
                RenderNode::Element {
                    tag: "img",
                    attrs: vec![
                        (
                            "src",
                            "chrome://browser/skin/zen-icons/plus.svg".to_string(),
                        ),
                        ("draggable", "false".to_string()),
                        ("alt", String::new()),
                    ],
                    children: vec![],
                },
                RenderNode::Element {
                    tag: "span",
                    attrs: vec![(
                        "data-l10n-id",
                        "library-space-routing-new-button".to_string(),
                    )],
                    children: vec![],
                },
            ],
        },
        click: RoutingClickBinding::StartNewRoute,
    }
}

// --- Q1707: renderPanel (ZenLibrarySpaceRoutingSection.mjs:352-371) ---

/// The port-owned descriptor: the header + panel trees + the two
/// recorded ?inert boolean bindings (the FilterChipRender Q1671
/// precedent — the host wires the boolean parts). Probe b266_probe.js
/// G13-G21.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoutingPanelRender {
    /// The header div (class zen-library-filter-header) + its h2.
    pub header: RenderNode,
    /// The panel div > inner div (+ the when-guarded form result).
    pub panel: RenderNode,
    /// The recorded header ?inert=${!filtersOpen} binding value.
    pub header_inert: bool,
    /// The recorded inner ?inert=${!filtersOpen} binding value.
    pub inner_inert: bool,
}

/// Clean-room port: the filter panel (`renderPanel()`,
/// `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:352-371`,
/// Q1707 — size 19, SYNC, PUBLIC): the header h2 title ternary
/// (`draft?.id ? edit : new` — JS truthiness: undefined/null FALSY,
/// the numeric 0 FALSY TOO — probe G15) + the panel when-guard
/// (`when(!!draft, ...)` — fires on the object's EXISTENCE: id=0 or
/// id=null STILL fires the leg — probe G16/G18; the title ternary and
/// the when-guard are TWO different truthiness reads — recorded, NOT
/// unified). The form leg is the Q1708 seam.
pub fn render_panel(
    draft: Option<&Draft>,
    filters_open: bool,
    render_form: impl Fn(&Draft) -> RenderNode,
) -> RoutingPanelRender {
    // JS: data-l10n-id=${draft?.id
    //   ? "library-space-routing-edit-title"
    //   : "library-space-routing-new-title"}
    let title = match draft.and_then(|candidate| candidate.id) {
        Some(id) if id != 0 => "library-space-routing-edit-title",
        _ => "library-space-routing-new-title",
    };
    // JS: ?inert=${!this.filtersOpen} — recorded bindings (both divs).
    let inert = !filters_open;
    // JS: ${when(!!draft, () => this.#renderForm(draft))} — the Q1708
    // leg; !!draft fires on the EXISTENCE (the id-truthiness is separate).
    let form_children: Vec<RenderNode> = match draft {
        Some(candidate) => vec![render_form(candidate)],
        None => vec![],
    };
    RoutingPanelRender {
        header: RenderNode::Element {
            tag: "div",
            attrs: vec![("class", "zen-library-filter-header".to_string())],
            children: vec![RenderNode::Element {
                tag: "h2",
                attrs: vec![("data-l10n-id", title.to_string())],
                children: vec![],
            }],
        },
        panel: RenderNode::Element {
            tag: "div",
            attrs: vec![("class", "zen-library-filter-panel".to_string())],
            children: vec![RenderNode::Element {
                tag: "div",
                attrs: vec![("class", "zen-library-filter-panel-inner".to_string())],
                children: form_children,
            }],
        },
        header_inert: inert,
        inner_inert: inert,
    }
}

// --- Q1710: shown (ZenLibrarySpaceRoutingSection.mjs:487-498) ---

/// The port-side route carrier (the B043 Route contract has NO open_in —
/// the host-extract, the source_url B343 precedent): the fields the
/// six-pack reads (id — the repeat key; match_type — the Q1712 leg;
/// open_in — the shown filter + the Q1712 leg; reference — the shown
/// reference leg). Probe b266_probe.js G22-G28.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoutingRouteParts {
    /// `route.id` — the repeat key (rides host-side — lit diffing).
    pub id: String,
    /// `route.matchType` — the Q1712 leg reads it (MATCH_TYPES table).
    pub match_type: String,
    /// `route.openIn` — the destination (the shown space-name leg).
    pub open_in: String,
    /// `route.reference` — the shown reference leg.
    pub reference: String,
}

/// Clean-room port: the search filter (the `get #shown()`,
/// `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:487-498`,
/// Q1710 — size 11, SYNC, PRIVATE getter): the query toLowerCase once;
/// the empty query -> the ORIGINAL routes (QUIRK — the JS returns the
/// SAME array identity; the Rust form returns a copy — recorded, NOT
/// fixed); else the filter: the reference leg OR the space-name leg
/// (the in-module Q1662 DONE port — the ??-empty leg: an unknown
/// openIn reads "" — no crash, probe G27).
pub fn shown(
    search_query: &str,
    routes: &[RoutingRouteParts],
    spaces: &[RoutingSpaceParts],
) -> Vec<RoutingRouteParts> {
    // JS: const query = this.searchQuery.toLowerCase();
    let query = search_query.to_lowercase();
    // JS: if (!query) return this.routes; — the identity branch (QUIRK).
    if query.is_empty() {
        return routes.to_vec();
    }
    // JS: return this.routes.filter(route =>
    //   route.reference.toLowerCase().includes(query)
    //   || this.#spaceName(route.openIn).toLowerCase().includes(query));
    routes
        .iter()
        .filter(|route| {
            route.reference.to_lowercase().contains(query.as_str())
                || space_name(&route.open_in, spaces)
                    .to_lowercase()
                    .contains(query.as_str())
        })
        .cloned()
        .collect()
}

// --- Q1711: renderItems (ZenLibrarySpaceRoutingSection.mjs:499-519) ---

/// The port-owned items content (the RenderItemsContent history.rs
/// Q1626 precedent — One = the empty guard div, Many = the repeat
/// items). Probe b266_probe.js G29-G35.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RoutingItemsContent {
    /// The empty-guard div (class zen-library-empty + the l10n ternary).
    One(RenderNode),
    /// The repeat items — the Q1712 leg results in insertion order;
    /// the repeat key route.id rides host-side (lit diffing — NEVER
    /// in the DOM — the history.rs Q1626 precedent).
    Many(Vec<RenderNode>),
}

/// Clean-room port: the items list (`renderItems()`,
/// `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:499-519`,
/// Q1711 — size 20, SYNC, PUBLIC): the shown.length guard (empty ->
/// the div.zen-library-empty + the l10n ternary `this.routes.length
/// ? no-results : empty` — the routes length is a SEPARATE field,
/// probe G29/G30); else the repeat over shown (the Q1712 leg fires
/// per item, insertion order — probe G34).
pub fn render_items(
    shown_routes: &[RoutingRouteParts],
    routes_len: usize,
    render_route: impl Fn(&RoutingRouteParts) -> RenderNode,
) -> RoutingItemsContent {
    // JS: const shown = this.#shown; if (!shown.length) return html`...`;
    if shown_routes.is_empty() {
        // JS: data-l10n-id=${this.routes.length
        //   ? "library-space-routing-no-results"
        //   : "library-space-routing-empty"}
        let l10n_id = if routes_len > 0 {
            "library-space-routing-no-results"
        } else {
            "library-space-routing-empty"
        };
        RoutingItemsContent::One(RenderNode::Element {
            tag: "div",
            attrs: vec![
                ("class", "zen-library-empty".to_string()),
                ("data-l10n-id", l10n_id.to_string()),
            ],
            children: vec![],
        })
    } else {
        // JS: return repeat(shown, route => route.id,
        //   route => this.#renderRoute(route));
        RoutingItemsContent::Many(shown_routes.iter().map(render_route).collect())
    }
}

// --- Q1713: renderFooter (ZenLibrarySpaceRoutingSection.mjs:580-591) ---

/// The recorded onPick binding — the host wires the DONE
/// set_default_external port (Q1705). The B243 recorded-call precedent.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SetDefaultExternalBinding;

/// Clean-room port: the footer (`renderFooter()`,
/// `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:580-591`,
/// Q1713 — size 11, SYNC, PUBLIC): the div.zen-library-routing-footer
/// wrapping the h3 (l10n VERBATIM) + the Q1709 picker leg. The
/// defaultExternalRoute is the host-extract of the DONE
/// get_default_external_route (routing_ops.rs:64); the onPick wrapper
/// `value => #setDefaultExternal(value)` is recorded as the marker
/// (the host wires Q1705). Probe b266_probe.js G36-G40.
pub fn render_footer(
    default_external_route: &str,
    render_space_picker: impl Fn(&str, SetDefaultExternalBinding) -> RenderNode,
) -> RenderNode {
    // JS: return html`<div class="zen-library-routing-footer">
    //   <h3 data-l10n-id="library-space-routing-external-links"></h3>
    //   ${this.#renderSpacePicker(
    //     lazy.gZenSpaceRoutingManager.getDefaultExternalRoute(),
    //     value => this.#setDefaultExternal(value))}</div>`;
    RenderNode::Element {
        tag: "div",
        attrs: vec![("class", "zen-library-routing-footer".to_string())],
        children: vec![
            RenderNode::Element {
                tag: "h3",
                attrs: vec![(
                    "data-l10n-id",
                    "library-space-routing-external-links".to_string(),
                )],
                children: vec![],
            },
            render_space_picker(default_external_route, SetDefaultExternalBinding),
        ],
    }
}
