// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

// --- B232: the ZenSpaceRoutingManager callbacks/predicates family
// --- (ZenSpaceRoutingManager.sys.mjs :65/:78/:201/:221/:230/:253) —
// --- Q2345/Q2346/Q2350/Q2351/Q2352/Q2353 — 6 порта (QUESTIONS
// --- #27; проба b232_probe.js PROBE_OK). Seam-паттерн B223+
// --- (делегации через швы — leg-свидетели). Зависимости через
// --- швы: startupExternalRoute (Q2349), routeToWorkspace (Q2367),
// --- isMostRecentBrowserWindow (Q2368), getRedirectTargetWorkspaceId
// --- (Q2354), addRouteForSelected (Q2381 DONE — шов, не direct-
// --- вызов: Q2346 передаёт массив табов, а не извлечённые хосты).
// --- Leading-`#` снят у приватных (B171).

// --- B392: the onBeforeAddTab pre-router (Q2347) composes the DONE
// --- sibling ports (should_skip_processing Q2366 + route_uri Q2369
// --- B391) — the sibling-module imports (the wave_path.rs:20 house
// --- precedent).
use super::routing_ops::{route_uri, RouteRecord};
use super::routing_predicates::{should_skip_processing, SkipProcessingProbe, SKIP_TYPE_NONE};

/// Clean-room port: the tab-close count updater
/// (`#updateTabCloseCountState(event)` —
/// `src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs:65`,
/// Q2345 — size 7 — PRIVATE): the getElementById leg + the
/// VERBATIM «context_zen-add-domain-to-routing» id + the l10n
/// setArgs leg (the {tabCount} options-object content carried by
/// the seam; the window/document/l10n/gBrowser chains + the
/// selectedTabs.length read host-side) — ALWAYS 2 legs (probe P1
/// witnesses). Leading-`#` dropped (B171).
pub fn update_tab_close_count_state(
    tab_count: u64,
    get_element_by_id: impl FnOnce(&str) -> u64,
    set_args: impl FnOnce(u64, u64),
) {
    // JS: window.document.getElementById(
    // "context_zen-add-domain-to-routing"); — the VERBATIM id.
    let element = get_element_by_id("context_zen-add-domain-to-routing");
    // JS: window.document.l10n.setArgs(element, { tabCount:
    // window.gBrowser.selectedTabs.length }); — the options-object
    // content (tabCount) flows as the seam argument.
    set_args(element, tab_count);
}

/// Clean-room port: the add-selected-to-routing callback
/// (`#onAddSelectedToRouting(event)` —
/// `src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs:78`,
/// Q2346 — size 7 — PRIVATE): the IN-PORT TERNARY (multiselected
/// ? the selectedTabs array : the single contextTab wrapped) +
/// the addRouteForSelected delegation (Q2381 DONE — the seam, not
/// the direct call: this function passes the tab array, the host
/// extraction lives in the Q2381 port) — ALWAYS 1 leg (the
/// ternary witnessed via the seam argument; probe P2 witnesses).
/// The event.target.documentGlobal/TabContextMenu/gBrowser chains
/// host-side. Leading-`#` dropped (B171).
pub fn on_add_selected_to_routing(
    multiselected: bool,
    selected_tabs: Vec<u64>,
    context_tab: u64,
    window: u64,
    add_route_for_selected: impl FnOnce(Vec<u64>, u64),
) {
    // JS: const tabs = window.TabContextMenu.contextTab
    // .multiselected ? window.gBrowser.selectedTabs :
    // [window.TabContextMenu.contextTab]; — the IN-PORT TERNARY.
    let tabs = if multiselected {
        selected_tabs
    } else {
        vec![context_tab]
    };
    // JS: this.addRouteForSelected(tabs, window); — the Q2381
    // DONE delegation (the seam carries the array + the window).
    add_route_for_selected(tabs, window);
}

// --- B392 EXTENSION: the onBeforeAddTab pre-router (Q2347 — the
// --- addTab pre-router composing the two DONE sibling ports).
// --- Inserted AFTER on_add_selected_to_routing (JS `:78`) and BEFORE
// --- route_startup_tab (JS `:201`) — the original line order `:78` <
// --- `:95` < `:201` (the B389 section-order precedent).

/// Clean-room port: the workspace-lookup product of the addTab
/// pre-router — the `win.gZenWorkspaces.getWorkspaceFromId` FFI
/// result (`src/zen/space-routing/ZenSpaceRoutingManager.sys.
/// mjs:119-120`: the `targetWorkspace` reads at `:123`/`:125` are
/// `containerTabId` + `name`). DOMAIN (RECORDED — QUESTIONS B392):
/// the containerTabId NUMBER domain rides `u64` (the house
/// SpaceData.container_tab_id domain — sync/model.rs:304); the `name`
/// String domain rides the house SpaceData.name (the absent/non-string
/// name leg is UNREPRESENTABLE — host-conducted; the realistic domain:
/// the workspace always carries a name).
#[derive(Clone, Debug, PartialEq)]
pub struct WorkspaceRouteTarget {
    /// JS `:123` — `userContextId = targetWorkspace.containerTabId;`
    /// (the NUMBER containerTabId domain — test deepEqual witness).
    pub container_tab_id: u64,
    /// JS `:125` — `targetWorkspaceName = targetWorkspace.name;`
    pub name: String,
}

/// Clean-room port: the addTab pre-router result carrier — the five
/// JS result members (`:93` docstring + BOTH returns `:105-111`/
/// `:130-136`): `shouldEarlyExit` (the DEAD-FALSE quirk — BOTH
/// returns carry `false`), `userContextId` (null until the workspace
/// is found), `isRouteFound`, `targetRoute` (null in the skip branch;
/// the resolved route string otherwise) and `targetWorkspaceName`.
#[derive(Clone, Debug, PartialEq)]
pub struct OnBeforeAddTabResult {
    /// JS `:106`/`:131` — `shouldEarlyExit: false;` — ALWAYS false
    /// (the DEAD-FALSE quirk — the `:88` docstring «can be used to
    /// stop the tab» suggests otherwise; RECORDED, NOT fixed).
    pub should_early_exit: bool,
    /// JS `:96`/`:123` — `userContextId` (null / containerTabId).
    pub user_context_id: Option<u64>,
    /// JS `:97`/`:124` — `isRouteFound` (false / true).
    pub is_route_found: bool,
    /// JS `:98`/`:114` — `targetRoute` (null / the resolved route).
    pub target_route: Option<String>,
    /// JS `:99`/`:125` — `targetWorkspaceName` (null / name).
    pub target_workspace_name: Option<String>,
}

/// Clean-room port: the addTab pre-router (`onBeforeAddTab(uriString,
/// options, win)` — `src/zen/space-routing/ZenSpaceRoutingManager.sys.
/// mjs:95-137`, Q2347 — size 43, SYNC, PUBLIC method — B360 plain-fn):
/// the tab-creation pre-router that composes TWO DONE sibling ports
/// (the skip classifier `should_skip_processing` Q2366 + the route
/// resolver `route_uri` Q2369 — B391) and the `win.gZenWorkspaces.
/// getWorkspaceFromId` FFI lookup (UNPORTED — the B223 seam
/// precedent). The real caller: engine Tabbrowser.sys.mjs:4051
/// (`addTab` — the result feeds the `shouldEarlyExit`/`isRouteFound`/
/// `userContextId` reads; name-only citation). DOMAIN (RECORDED —
/// QUESTIONS B392): (1) `uri_string: Option<&str>` — the pass-through
/// to `route_uri` (the B391 domain: the undefined-leg rides None ->
/// the predicate gate-1 false; the non-string typeof leg is
/// UNREPRESENTABLE — the callers pass string or undefined only);
/// (2) `probe: SkipProcessingProbe` (Copy) — the host-extract of the
/// options members + `win.gZenStartup.isReady`; `probe.from_external`
/// is REUSED for the `route_uri` call (the SAME `options.fromExternal`
/// JS member — `:114` routeUri reads it); (3) `routes` +
/// `default_external_route` — the host-extracted `this.getAllRoutes()`
/// / `this.getDefaultExternalRoute()` reads (the B360 convention);
/// (4) the seam `log_error: impl Fn(String)` threads into `route_uri`
/// (the regex catch leg — the B352/B391 precedent; `Fn` NOT `FnOnce`
/// — route_uri's LOOP calls it N times); (5) the seam
/// `get_workspace_from_id: impl FnOnce(&str) -> Option<WorkspaceRouteTarget>`
/// — the FFI leg (exactly 0-or-1 calls — the default switch arm; the
/// FnOnce single-call house shape). QUIRKS (probe b392_probe.js 13/13
/// — Node host-language reimplementation): (1) the SKIP branch
/// returns the ALL-DEFAULTS result BEFORE routeUri (probes P1/P2/P7 —
/// the routes DO contain a matching route); (2) the
/// `most-recent-space` switch case BREAKS — the lookup NEVER fires
/// (probe P3 — the lookup-call witness); (3) the matched route +
/// FOUND workspace -> the three reads (probe P4 — the lookup argument
/// = the route openIn id, NOT the uriString — probe P13); (4) the
/// matched route + MISSING workspace -> the targetRoute STAYS set
/// (probe P5); (5) the external default rides the lookup (probe P6);
/// (6) the DEAD-FALSE shouldEarlyExit in BOTH returns (probe P12 —
/// RECORDED, NOT fixed); (7) the loose `!=` at `:102` — both sides
/// are ALWAYS strings (no coercion domain — the strict Rust `!=` is
/// identical).
#[must_use]
pub fn on_before_add_tab(
    uri_string: Option<&str>,
    probe: SkipProcessingProbe,
    routes: &[RouteRecord],
    default_external_route: &str,
    log_error: impl Fn(String),
    get_workspace_from_id: impl FnOnce(&str) -> Option<WorkspaceRouteTarget>,
) -> OnBeforeAddTabResult {
    // JS :96-99 — let userContextId = null; let isRouteFound = false;
    //     let targetRoute = null; let targetWorkspaceName = null; — the
    //     four defaults (the JS mutation at `:114` rides the `route`
    //     binding below; the early return moves the None out).
    let mut user_context_id: Option<u64> = None;
    let mut is_route_found = false;
    let target_route: Option<String> = None;
    let mut target_workspace_name: Option<String> = None;

    // JS :101-112 — if (this.#shouldSkipProcessing(options, win) !=
    //     nsZenSpaceRoutingManager.SKIP_TYPE.NONE) { return {
    //     shouldEarlyExit: false, userContextId, isRouteFound,
    //     targetRoute, targetWorkspaceName }; } — the ALL-DEFAULTS
    //     early return BEFORE routeUri (the loose `!=` — both sides
    //     are ALWAYS strings; the DONE Q2366 port direct call).
    if should_skip_processing(probe) != SKIP_TYPE_NONE {
        return OnBeforeAddTabResult {
            should_early_exit: false,
            user_context_id,
            is_route_found,
            target_route,
            target_workspace_name,
        };
    }

    // JS :114 — targetRoute = this.routeUri(uriString, options); — the
    //     DONE Q2369 port direct call (the host-extracted routes +
    //     default; the log_error seam re-borrow; probe.from_external
    //     = the SAME options.fromExternal member).
    let route = route_uri(
        uri_string,
        routes,
        probe.from_external,
        default_external_route,
        &log_error,
    );

    // JS :115-128 — switch (targetRoute) { case "most-recent-space":
    //     break; default: { const targetWorkspace = win.gZenWorkspaces.
    //     getWorkspaceFromId(targetRoute); if (targetWorkspace) { ... } } }
    //     — the case BREAKS (the do-nothing arm); the DEFAULT arm does
    //     the ONE FFI lookup (the seam).
    const MOST_RECENT_SPACE_ROUTE: &str = "most-recent-space";
    if route != MOST_RECENT_SPACE_ROUTE {
        // JS :122-126 — if (targetWorkspace) { userContextId =
        //     targetWorkspace.containerTabId; isRouteFound = true;
        //     targetWorkspaceName = targetWorkspace.name; } — the
        //     JS if WITHOUT else (the seam's None leg = the implicit
        //     no-op: the three reads stay default; the targetRoute
        //     STAYS set — probe P5).
        if let Some(workspace) = get_workspace_from_id(&route) {
            user_context_id = Some(workspace.container_tab_id);
            is_route_found = true;
            target_workspace_name = Some(workspace.name);
        }
    }

    // JS :130-136 — return { shouldEarlyExit: false, userContextId,
    //     isRouteFound, targetRoute, targetWorkspaceName }; — the
    //     shouldEarlyExit STILL false (the DEAD-FALSE quirk).
    OnBeforeAddTabResult {
        should_early_exit: false,
        user_context_id,
        is_route_found,
        target_route: Some(route),
        target_workspace_name,
    }
}

/// Clean-room port: the startup tab router
/// (`async routeStartupTab(initialTab, win)` —
/// `src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs:201`,
/// Q2350 — size 8 — ASYNC): the startupExternalRoute leg (Q2349
/// seam) + the STRING TRUTHINESS guard (!targetRoute → 1 leg +
/// early return) + the AWAIT routeToWorkspace leg (Q2367 seam;
/// the VERBATIM false literal — the third argument) — 1/2 legs
/// (probe P3 witnesses). The async Promise wrapper is host-side
/// (B224 sync-port convention; the await point is the ORDERED
/// seam). Leading-`#` absent (PUBLIC method — B171 n/a).
pub fn route_startup_tab(
    initial_tab: u64,
    window: u64,
    startup_external_route: impl FnOnce(u64) -> Option<u64>,
    route_to_workspace: impl FnOnce(u64, u64, bool, u64),
) {
    // JS: const targetRoute = this.#startupExternalRoute(win); —
    // the Q2349 seam (unported — B223 delegation precedent).
    let target_route = startup_external_route(window);
    // JS: if (!targetRoute) { return; } — the TRUTHINESS guard
    // (1 leg + early return).
    if let Some(target_route) = target_route {
        // JS: await this.#routeToWorkspace(targetRoute,
        // initialTab, false, win); — the Q2367 seam (ORDERED
        // await; the VERBATIM false literal in-port).
        route_to_workspace(target_route, initial_tab, false, window);
    }
}

/// Clean-room port: the after-add-tab router
/// (`onAfterAddTab(uriString, newTab, options, win, beforeResult)`
/// — `src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs:221`,
/// Q2351 — size 8 — PUBLIC): the OPTIONAL-CHAINING read ladder
/// (beforeResult?.targetRoute — the read leg ONLY when
/// beforeResult exists) + the TRUTHINESS guard + the
/// routeToWorkspace delegation (the options.inBackground read
/// host-side) — 0/1/2 legs (probe P4 witnesses). DEAD PARAMETER:
/// uriString — the JS body never reads it (QUIRK — kept as
/// _uri_string, JS-signature fidelity; B226 dead-param precedent;
/// FINDINGS — NOT fixed). Leading-`#` absent (PUBLIC method).
pub fn on_after_add_tab(
    _uri_string: &str,
    new_tab: u64,
    in_background: bool,
    window: u64,
    before_result: Option<u64>,
    get_target_route: impl FnOnce(u64) -> Option<u64>,
    route_to_workspace: impl FnOnce(u64, u64, bool, u64),
) {
    // JS: const targetRoute = beforeResult?.targetRoute; — the
    // OPTIONAL CHAINING (the read leg ONLY when beforeResult
    // exists; the chain reads host-side).
    let target_route = match before_result {
        Some(handle) => get_target_route(handle),
        None => None,
    };
    // JS: if (!targetRoute) { return; } — the TRUTHINESS guard.
    if let Some(target_route) = target_route {
        // JS: this.#routeToWorkspace(targetRoute, newTab,
        // options.inBackground, win); — the Q2367 seam.
        route_to_workspace(target_route, new_tab, in_background, window);
    }
}

/// Clean-room port: the tab-selection defer predicate
/// (`shouldDeferTabSelection(beforeResult, win)` —
/// `src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs:230`,
/// Q2352 — size 7 — PUBLIC): the THREE-CONJUNCT SHORT-CIRCUIT
/// (isRouteFound && the STRICT-inequality targetRoute vs
/// activeWorkspace — the !== mirror on handles — &&
/// isMostRecentBrowserWindow) — the seam leg runs ONLY when both
/// data conjuncts pass (probe P5 matrix witnesses). The
/// gZenWorkspaces.activeWorkspace chain host-side. Leading-`#`
/// absent (PUBLIC method).
pub fn should_defer_tab_selection(
    is_route_found: bool,
    target_route: u64,
    active_workspace: u64,
    window: u64,
    is_most_recent_browser_window: impl FnOnce(u64) -> bool,
) -> bool {
    // JS: return (beforeResult.isRouteFound &&
    // beforeResult.targetRoute !== win.gZenWorkspaces
    // .activeWorkspace && this.#isMostRecentBrowserWindow(win));
    // — the Rust && short-circuits EXACTLY like the JS chain.
    is_route_found && target_route != active_workspace && is_most_recent_browser_window(window)
}

/// Clean-room port: the navigation redirect predicate
/// (`shouldRedirectNavigation(uriString, currentWorkspaceId, win)`
/// — `src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs:253`,
/// Q2353 — size 7 — PUBLIC): the getRedirectTargetWorkspaceId
/// delegation (Q2354 seam — unported) + the DOUBLE-NEGATION
/// TRUTHINESS (the JS !! mirror: Some → true; None → false —
/// the host maps the JS empty string to None; FINDINGS quirk) —
/// ALWAYS 1 leg (probe P6 witnesses). Leading-`#` absent (PUBLIC
/// method).
pub fn should_redirect_navigation(
    uri_string: &str,
    current_workspace_id: Option<u64>,
    window: u64,
    get_redirect_target_workspace_id: impl FnOnce(&str, Option<u64>, u64) -> Option<u64>,
) -> bool {
    // JS: return !!this.getRedirectTargetWorkspaceId(
    // uriString, currentWorkspaceId, win); — the Q2354 seam +
    // the !! TRUTHINESS mirror (is_some).
    get_redirect_target_workspace_id(uri_string, current_workspace_id, window).is_some()
}
