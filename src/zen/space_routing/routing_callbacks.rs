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
