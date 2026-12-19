// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room ports of the ZenSpaceRoutingManager private
//! PREDICATE pair (B315): the route-classifier and the
//! window-destination checker — the two `#` helpers the routing
//! flow consults together (`ZenSpaceRoutingManager.sys.mjs`
//! :280/:303-304/:320 — the destination-check flow). Original:
//! `src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs`
//! (:476-479, :489-498). The leading-`#` private markers DROP in
//! the Rust names (the B171 / Q2757 precedent). Host data (the
//! window state) rides through the seams — the B309 WindowCarrier
//! read family.

/// Clean-room port: the route classifier (`#isSpaceRoute(route)`
/// — `src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs:476-
/// 479`, Q2363 — size 3, SYNC, dom=no ffi=no): `return route
/// !== MOST_RECENT_SPACE_ROUTE && route !== LITTLE_WINDOW_ROUTE;`
/// — the PURE predicate over the TWO VERBATIM constants (the
/// `ZenSpaceRoutingManager.sys.mjs:16-17` module constants:
/// `"most-recent-space"` / `"little-window"` — the B308
/// MODIFIERS/LINK_ACTIONS constants-verbatim precedent). QUIRKS
/// (probe b315_probe.js 24/24 — Node v24 host-language
/// reimplementation): (1) the two special routes answer FALSE —
/// every other string (INCLUDING the empty one) answers TRUE
/// (probe R1/R2); (2) the comparison is CASE-SENSITIVE JS string
/// equality (probe R3); (3) the `&&` chain short-circuits — the
/// first match ends the evaluation (the result is the same either
/// way — pure).
pub fn is_space_route(route: &str) -> bool {
    // JS: const MOST_RECENT_SPACE_ROUTE = "most-recent-space";
    //     const LITTLE_WINDOW_ROUTE = "little-window"; — the
    //     module constants (:16-17) VERBATIM.
    const MOST_RECENT_SPACE_ROUTE: &str = "most-recent-space";
    const LITTLE_WINDOW_ROUTE: &str = "little-window";
    // JS: return route !== MOST_RECENT_SPACE_ROUTE
    //     && route !== LITTLE_WINDOW_ROUTE;
    route != MOST_RECENT_SPACE_ROUTE && route != LITTLE_WINDOW_ROUTE
}

/// Clean-room port: the window-destination checker
/// (`#isDisplayingWorkspace(win, workspaceId)` —
/// `src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs:489-
/// 498`, Q2364 — size 10, SYNC, dom=no ffi=no): the SIX-operand
/// `&&` chain over the window state — `!!win && !win.closed &&
/// !!win.toolbar?.visible && !!win.gZenStartup?.isReady &&
/// !!win.gZenWorkspaces?.workspaceEnabled &&
/// win.gZenWorkspaces.activeWorkspace === workspaceId`. The
/// `?.` chains resolve through the LAZY seams (each seam runs
/// ONLY when the chain reaches it — the JS short-circuit mirrors
/// operand-for-operand; the B312 per-read seam family). The
/// `!!` truthiness folds: the seam `Option<bool>` None (the
/// chain broken — the property absent) and `Some(false)` both
/// answer false (the LOOSE-guard convention, B258 precedent).
/// QUIRKS (probe b315_probe.js 24/24 — Node v24 host-language
/// reimplementation): (1) a falsy window (`None`) skips ALL
/// reads (probe Q2); (2) `win.closed` true skips the toolbar
/// read (probe Q3 — the B309 WindowCarrier closed-read family);
/// (3) a null toolbar/gZenStartup/gZenWorkspaces short-circuits
/// the chain at that operand (probe Q4/Q6/Q7); (4) the
/// `activeWorkspace` read happens ONLY when `workspaceEnabled`
/// is truthy — the guard (probe Q8: the read NEVER fires on a
/// falsy operand — the JS `?.` chain protects the direct
/// property access); (5) the final comparison is STRICT `===` —
/// a null activeWorkspace never equals the string id (probe
/// Q10); (6) QUIRK: `win.gZenWorkspaces` is read TWICE — the
/// `?.workspaceEnabled` chain AND the direct `activeWorkspace`
/// access (probe Q11: the getter fires twice; the Rust mirror
/// keeps the two reads as TWO seams — the per-site read model,
/// lesson 56); (7) the read order is closed -> toolbar ->
/// gZenStartup -> gZenWorkspaces (probe Q11).
pub fn is_displaying_workspace(
    win: Option<u64>,
    is_closed: impl FnOnce(u64) -> bool,
    get_toolbar_visible: impl FnOnce(u64) -> Option<bool>,
    get_startup_ready: impl FnOnce(u64) -> Option<bool>,
    get_workspace_enabled: impl FnOnce(u64) -> Option<bool>,
    get_active_workspace: impl FnOnce(u64) -> Option<String>,
    workspace_id: &str,
) -> bool {
    // JS: return !!win && ... — a falsy window skips everything.
    let win = match win {
        None => return false,
        Some(win) => win,
    };
    // JS: !win.closed && !!win.toolbar?.visible &&
    //     !!win.gZenStartup?.isReady &&
    //     !!win.gZenWorkspaces?.workspaceEnabled &&
    //     win.gZenWorkspaces.activeWorkspace === workspaceId;
    // — the `&&` chain short-circuits operand-for-operand (the
    //     seams run ONLY when the chain reaches them).
    !is_closed(win)
        && get_toolbar_visible(win).unwrap_or(false)
        && get_startup_ready(win).unwrap_or(false)
        && get_workspace_enabled(win).unwrap_or(false)
        // JS: the DIRECT access (no `?.`) — guarded by the
        //     workspaceEnabled operand above (probe Q8).
        && get_active_workspace(win).as_deref() == Some(workspace_id)
}
