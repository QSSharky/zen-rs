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
//!
//! B351 extends this home with the «tab routing decisions» PAIR —
//! the two predicates the addTab flow consults BEFORE a tab is
//! routed: `shouldUseRouteContainer` (:509-522 — the container
//! choice) and `#shouldSkipProcessing` (:531-544 — the skip
//! classifier). Same original file, same window-state reads.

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

// --- Q2365: shouldUseRouteContainer (ZenSpaceRoutingManager.sys.mjs:509) ---

/// Observed tri-state of the `userContextId` argument — the JS leg 1
/// discriminates ONLY `typeof userContextId === "undefined"` (the
/// STRICT typeof check — probe U1); the `?? 0` coalescing in the
/// comparison leg distinguishes `null` (coalesces to 0 — probe
/// U4/U5) from a Number. The `AdBlockerState` tri-enum precedent
/// (the `welcome_ops.rs` shape). The carrier models the OBSERVED
/// states only — the upstream container-flow tests
/// (`browser_space_routing_container.js`) pass undefined/numbers
/// explicitly; other JS types (string/boolean) are not
/// representable — the host-extract contract (FINDINGS record).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UserContextIdState {
    /// `typeof userContextId === "undefined"` — leg 1 answers true.
    Undefined,
    /// `null` — passes leg 1 (typeof "object"); the `?? 0`
    /// coalescing in the comparison leg turns it into 0.
    Null,
    /// A container id — the `?? 0` coalescing leaves it untouched.
    Number(i64),
}

/// Carrier for the workspaces state: the single `win?.gZenWorkspaces`
/// read (:514 — `const workspaces = win?.gZenWorkspaces;`) folded
/// into its two members — `workspaceEnabled` (the truthiness leg)
/// and `getActiveWorkspaceFromCache()?.containerTabId` (the
/// compared id). `workspaces_enabled` None (the workspaces object
/// nullish OR the flag falsy) and Some(false) BOTH answer false —
/// the `!` leg folds them (probe U7/U8). `source_container_id`
/// None (the cached workspace nullish OR the member absent) folds
/// through `?? 0` into 0 (probe U4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkspacesProbe {
    pub workspaces_enabled: Option<bool>,
    pub source_container_id: Option<i64>,
}

/// Clean-room port: the container-choice predicate
/// (`shouldUseRouteContainer(userContextId, fromExternal, win)` —
/// `src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs:509-522`,
/// Q2365 — size 14, SYNC, dom=no ffi=no — the EXPORT method maps to
/// pub fn): the tab takes the route's container when it has NO
/// container of its own (undefined) OR the link is external;
/// otherwise the workspaces must be enabled AND the tab's container
/// must equal the active workspace's container. QUIRKS (all pinned
/// by probe b351_probe.js (19/19), none fixed): (1) leg 1 —
/// `fromExternal` WINS for ANY userContextId state (probe U6);
/// (2) the `?? 0` coalescing — `null` becomes 0, and 0 === 0 CAN
/// match the source container (probe U4/U5 — the null-vs-zero
/// quirk); (3) the workspaces-enabled leg folds nullish AND false
/// into FALSE even when the container comparison WOULD match
/// (probe U7/U8); (4) the typeof check is STRICT — ONLY undefined
/// trips leg 1 (probe U1).
#[must_use]
pub fn should_use_route_container(
    user_context_id: UserContextIdState,
    from_external: bool,
    workspaces: WorkspacesProbe,
) -> bool {
    // JS: if (typeof userContextId === "undefined" || fromExternal) {
    //     return true;
    // }
    if matches!(user_context_id, UserContextIdState::Undefined) || from_external {
        return true;
    }
    // JS: const workspaces = win?.gZenWorkspaces;
    //     if (!workspaces?.workspaceEnabled) {
    //         return false;
    //     }
    // — the `!` leg folds the nullish workspaces object (None) and
    //   the falsy flag (Some(false)) into the SAME false answer.
    if workspaces.workspaces_enabled != Some(true) {
        return false;
    }
    // JS: const sourceContainerId =
    //     workspaces.getActiveWorkspaceFromCache()?.containerTabId ?? 0;
    let source_container_id = workspaces.source_container_id.unwrap_or(0);
    // JS: return (userContextId ?? 0) === sourceContainerId;
    // — the `??` coalescing folds null into 0; undefined already
    //   answered true above, so the arm keeps the match TOTAL
    //   without a panic path.
    let tab_container_id = match user_context_id {
        UserContextIdState::Number(id) => id,
        UserContextIdState::Null | UserContextIdState::Undefined => 0,
    };
    tab_container_id == source_container_id
}

// --- Q2366: shouldSkipProcessing (ZenSpaceRoutingManager.sys.mjs:531) ---

/// `SKIP_TYPE.NONE` (:25) — the "process this tab" answer; the
/// addTab caller (:102-104) compares `!= SKIP_TYPE.NONE`.
pub const SKIP_TYPE_NONE: &str = "none";
/// `SKIP_TYPE.SKIPPED_TAB` (:26) — the tab explicitly opts out.
pub const SKIP_TYPE_SKIPPED_TAB: &str = "skipped_tab";
/// `SKIP_TYPE.RESTORED_TAB` (:27) — a restored tab arriving before
/// startup is ready.
pub const SKIP_TYPE_RESTORED_TAB: &str = "restored_tab";

/// Carrier for the skip classifier: the tab-creation option legs
/// (host-extracted booleans — the JS leg-1 TRUTHINESS
/// (`options.skipRoute || options.pinned || options.tabGroup`,
/// :532) rides the host conversion; probe S8 pins the JS
/// semantics) and the `win.gZenStartup.isReady` boolean (:539).
/// QUIRK: the JS reads `win.gZenStartup.isReady` WITHOUT `?.` — a
/// nullish gZenStartup THROWS the TypeError; the port host-extracts
/// the boolean, so the throw path is HOST-SIDE (probe S9 —
/// FINDINGS record).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SkipProcessingProbe {
    pub skip_route: bool,
    pub pinned: bool,
    pub tab_group: bool,
    pub from_external: bool,
    pub startup_ready: bool,
}

/// Clean-room port: the skip classifier
/// (`#shouldSkipProcessing(options, win)` —
/// `src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs:531-544`,
/// Q2366 — size 14, SYNC, dom=no ffi=no; the leading-`#` private
/// marker DROPS in the Rust name — the B171 / Q2757 precedent):
/// answers WHICH rule keeps the tab out of the routing flow —
/// SKIPPED_TAB (the tab explicitly opts out), RESTORED_TAB (a
/// restored tab arriving before startup is ready) or NONE (process
/// it). QUIRKS (all pinned by probe b351_probe.js (19/19), none
/// fixed): (1) the leg ORDER rides verbatim — the opt-out flags win
/// over the startup leg (probe S7); (2) the startup leg KEEPS
/// external links routing even when startup is NOT ready (probe S5
/// — the :536-538 comment: restored tabs stay in their saved spaces
/// WHILE external links still route); (3) NONE means "DO NOT
/// skip" — the caller's `!= SKIP_TYPE.NONE` check reads the
/// inversion (probe S4-S6); (4) QUIRK (FINDINGS record, NOT fixed):
/// the JSDoc `@returns` (:529) says "The type of skip or null if
/// not skipped" — the CODE returns the string "none", NEVER null;
/// the port mirrors the CODE (the wire format the caller compares
/// against).
#[must_use]
pub fn should_skip_processing(options: SkipProcessingProbe) -> &'static str {
    // JS: if (options.skipRoute || options.pinned || options.tabGroup) {
    //     return nsZenSpaceRoutingManager.SKIP_TYPE.SKIPPED_TAB;
    // }
    if options.skip_route || options.pinned || options.tab_group {
        return SKIP_TYPE_SKIPPED_TAB;
    }
    // JS: if (!win.gZenStartup.isReady && !options.fromExternal) {
    //     return nsZenSpaceRoutingManager.SKIP_TYPE.RESTORED_TAB;
    // }
    // — the DIRECT access (no `?.`): a nullish gZenStartup throws
    //   HOST-SIDE (the carrier host-extracts the boolean).
    if !options.startup_ready && !options.from_external {
        return SKIP_TYPE_RESTORED_TAB;
    }
    // JS: return nsZenSpaceRoutingManager.SKIP_TYPE.NONE;
    // — the JSDoc says "null if not skipped" but the CODE returns
    //   the string "none" — the port mirrors the CODE (FINDINGS).
    SKIP_TYPE_NONE
}
