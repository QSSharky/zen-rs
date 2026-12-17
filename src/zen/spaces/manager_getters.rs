// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room ports of the ZenSpaceManager strip/container accessor
//! family (B118): the tabbox children getters, the essentials
//! animation gate, the container-id chain and the essentials-section
//! delegation. Original: `src/zen/spaces/ZenSpaceManager.mjs`
//! (:320-322, :324-328, :330-332, :427-431, :433-435, :479-481).
//! Host data (the strip element, the workspace cache, the sections)
//! is caller-side; every DOM/state operation is a seam. Naming:
//! `manager_*` module — the ZenSpaceManager accessor family, the
//! glance `manager_accessors` precedent.

/// Clean-room `get tabboxChildren()`. Original
/// `src/zen/spaces/ZenSpaceManager.mjs:320-322` (Q2643): the strip
/// children as a plain array — `Array.from(this.activeWorkspaceStrip?
/// .children || [])`. The OPTIONAL-CHAINING fallback (probe P1a/P1b:
/// a null/undefined strip yields `undefined` children, and `|| []`
/// turns it into an empty array); an EMPTY children collection is
/// still an object (truthy) — `Array.from` of it is `[]` (P1d). The
/// children travel as `Option<&[u64]>` handles (None = no strip).
pub fn tabbox_children(active_workspace_strip_children: Option<&[u64]>) -> Vec<u64> {
    // JS: return Array.from(this.activeWorkspaceStrip?.children || []);
    match active_workspace_strip_children {
        Some(children) => children.to_vec(),
        None => Vec::new(),
    }
}

/// Clean-room `get tabboxChildrenWithoutEmpty()`. Original
/// `src/zen/spaces/ZenSpaceManager.mjs:324-328` (Q2644): the strip
/// children FILTERED by the VERBATIM `"zen-empty-tab"` attribute —
/// `this.tabboxChildren.filter(child => !child.hasAttribute(
/// "zen-empty-tab"))`. The attribute-name literal lives IN the port
/// (the seam receives it — B115 selector-template precedent); the
/// input IS the Q2643 getter's output (the family chain, probe
/// P7a). Filter semantics: removal without reordering (P2a-P2d).
pub fn tabbox_children_without_empty(
    tabbox_children_result: &[u64],
    child_has_attribute: impl Fn(u64, &str) -> bool,
) -> Vec<u64> {
    // JS: return this.tabboxChildren.filter(
    //         child => !child.hasAttribute("zen-empty-tab"));
    tabbox_children_result
        .iter()
        .copied()
        .filter(|child| {
            // JS: the attribute name — VERBATIM (1st occurrence).
            !child_has_attribute(*child, "zen-empty-tab")
        })
        .collect()
}

/// Clean-room `get shouldAnimateEssentials()`. Original
/// `src/zen/spaces/ZenSpaceManager.mjs:330-332` (Q2645): the
/// essentials animation gate — `this.containerSpecificEssentials ||
/// !!this.creatingWorkspaceId`. The first operand is the bool pref
/// (:143 `Services.prefs.getBoolPref`); `||` SHORT-CIRCUITS (P3e:
/// the second operand is never read when the pref is true).
/// `creatingWorkspaceId` is a string|null field (:58/:1688 — the
/// workspace uuid): `!!` truthiness — null/"" falsy, non-empty
/// truthy (P3c/P3d); the u64 decomposition maps null/empty to 0 and
/// any uuid handle to a non-zero id.
pub fn should_animate_essentials(
    container_specific_essentials: bool,
    creating_workspace_id: u64,
) -> bool {
    // JS: return this.containerSpecificEssentials || !!this.creatingWorkspaceId;
    container_specific_essentials || creating_workspace_id != 0
}

/// Clean-room `#spaceContainerId(aWorkspace)`. Original
/// `src/zen/spaces/ZenSpaceManager.mjs:427-431` (Q2650): the
/// container-id extraction — `typeof aWorkspace?.containerTabId ===
/// "number" ? aWorkspace.containerTabId : 0`. The TYPE GUARD is the
/// body: a null/undefined workspace (optional chaining), a missing
/// field, or a NON-number containerTabId (e.g. the string "5" —
/// P4d) all yield 0; a number yields ITSELF — including 0 (P4e: 0
/// is a number, returned as-is — the fallback path and the value
/// path coincide). `Option<u64>` models `undefined` (None) vs a
/// number (Some).
pub fn space_container_id(a_workspace_container_tab_id: Option<u64>) -> u64 {
    // JS: return typeof aWorkspace?.containerTabId === "number"
    //         ? aWorkspace.containerTabId
    //         : 0;
    a_workspace_container_tab_id.unwrap_or(0)
}

/// Clean-room `getCurrentSpaceContainerId()`. Original
/// `src/zen/spaces/ZenSpaceManager.mjs:433-435` (Q2651): the
/// delegation chain — `this.#spaceContainerId(
/// this.getActiveWorkspaceFromCache())`. The cache lookup (workspace
/// or null) and the containerTabId field read are seams; the
/// typeof-guard/fallback step IS the same-module `space_container_id`
/// port (the composition is the function's entire body — probe
/// P5a/P5b/P5c).
pub fn get_current_space_container_id(
    get_active_workspace_from_cache: impl FnOnce() -> Option<u64>,
    workspace_container_tab_id: impl Fn(u64) -> Option<u64>,
) -> u64 {
    // JS: return this.#spaceContainerId(this.getActiveWorkspaceFromCache());
    let workspace = get_active_workspace_from_cache();
    let container_tab_id = workspace.and_then(workspace_container_tab_id);
    // JS: #spaceContainerId — the Q2650 port (same module).
    space_container_id(container_tab_id)
}

/// Clean-room `getCurrentEssentialsContainer()`. Original
/// `src/zen/spaces/ZenSpaceManager.mjs:479-481` (Q2653): the
/// delegation chain — `this.getEssentialsSection(
/// this.getCurrentSpaceContainerId())`. The container id comes from
/// the same-module Q2651 port (which chains Q2650); the section
/// lookup is a seam — `getEssentialsSection` (:382) CREATES a
/// missing element, so its result is NEVER null (probe P6c): the
/// delegation passes the section's return type through unchanged
/// (the host picks the handle representation).
pub fn get_current_essentials_container<R>(
    get_active_workspace_from_cache: impl FnOnce() -> Option<u64>,
    workspace_container_tab_id: impl Fn(u64) -> Option<u64>,
    get_essentials_section: impl FnOnce(u64) -> R,
) -> R {
    // JS: return this.getEssentialsSection(this.getCurrentSpaceContainerId());
    let container_id =
        get_current_space_container_id(get_active_workspace_from_cache, workspace_container_tab_id);
    get_essentials_section(container_id)
}

/// Clean-room `getFolderRoot(tab)` (the inner function of
/// `organizeTabsToWorkspaceSections`, `ZenSpaceManager.mjs:510`,
/// Q2657): the folder-group chain walk — `let root = tab?.group;
/// while (root?.group) { root = root?.group; } return root || tab;`
/// walks the group links UP to the topmost groupless node and falls
/// back to the tab itself when no group exists (probe P1a-P1e). The
/// chain is a `group_of` seam (tab → parent group or None); the loop
/// condition reads the link ONCE per iteration (the JS body re-reads
/// it — observationally identical for a pure seam).
pub fn get_folder_root(tab: u64, group_of: impl Fn(u64) -> Option<u64>) -> u64 {
    // JS: let root = tab?.group;
    let mut root = group_of(tab);
    // JS: while (root?.group) { root = root?.group; }
    while let Some(next) = root.and_then(&group_of) {
        root = Some(next);
    }
    // JS: return root || tab;
    root.unwrap_or(tab)
}

/// Clean-room `get canCollectSessionRestoreFragments()` (Q2658):
/// the session-restore collection gate — `this.
/// _hasInitializedTabsStrip && !!this.activeWorkspaceElement?
/// .tabsContainer`. The `&&` SHORT-CIRCUITS (P2b: the container is
/// never consulted when the strip is uninitialized); the `!!`
/// truthiness maps the optional-chained container (null/undefined →
/// falsy, element → truthy) onto `Option<u64>` (P2c).
pub fn can_collect_session_restore_fragments(
    has_initialized_tabs_strip: bool,
    active_workspace_tabs_container: Option<u64>,
) -> bool {
    // JS: return (this._hasInitializedTabsStrip &&
    //         !!this.activeWorkspaceElement?.tabsContainer);
    has_initialized_tabs_strip && active_workspace_tabs_container.is_some()
}

/// Clean-room `beginSessionRestoreFragments()` (Q2659): the
/// fragments-map reset — `this.#sessionRestoreFragments = new Map()`.
/// EACH call creates a FRESH Map (P3b: no reuse — the previous map
/// is discarded); the write is the seam's identity (the Map itself
/// is host state).
pub fn begin_session_restore_fragments(set_fragments_map: impl FnOnce()) {
    // JS: this.#sessionRestoreFragments = new Map();
    set_fragments_map();
}

/// Clean-room `initializeWorkspaceNavigation()` (Q2664): the
/// navigation bootstrap sequencer — TWO legs in FIXED order (probe
/// P4a): setupAppCommandHandlers (Q2665), setupSidebarHandlers
/// (Q2668). Exactly two legs per call (P4b — no guards).
pub fn initialize_workspace_navigation(
    setup_app_command_handlers: impl FnOnce(),
    setup_sidebar_handlers: impl FnOnce(),
) {
    // JS: this.#setupAppCommandHandlers();
    setup_app_command_handlers();
    // JS: this.#setupSidebarHandlers();
    setup_sidebar_handlers();
}

/// Clean-room `get _hoveringSidebar()` (Q2666): the sidebar hover
/// probe — `gNavToolbox.hasAttribute("zen-has-implicit-hover")`. The
/// attribute-name literal is VERBATIM and lives IN the port (the
/// seam receives it — B115/B118 literal precedent); the read is a
/// pure boolean (P5a/P5b).
pub fn _hovering_sidebar(has_attribute: impl FnOnce(&str) -> bool) -> bool {
    // JS: return gNavToolbox.hasAttribute("zen-has-implicit-hover");
    // JS: the attribute name — VERBATIM.
    has_attribute("zen-has-implicit-hover")
}

/// Clean-room `get privateWindowOrDisabled()` (Q2676): the
/// private/disabled gate — `!this.shouldHaveWorkspaces ||
/// !this.currentWindowIsSyncing`. The negated-disjunction is De
/// Morgan-equivalent to `!(a && b)` (P6e witness); the truth table
/// has exactly ONE false cell (both operands good — P6c).
/// Consumers: _handleAppCommand (:648), the wheel handler (:681) —
/// P7b.
pub fn private_window_or_disabled(
    should_have_workspaces: bool,
    current_window_is_syncing: bool,
) -> bool {
    // JS: return !this.shouldHaveWorkspaces || !this.currentWindowIsSyncing;
    !should_have_workspaces || !current_window_is_syncing
}

/// Clean-room `observerFunction` (the bookmarks-update closure,
/// `ZenSpaceManager.mjs:183-187`, Q2633): the THREE-STEP chain —
/// delete the workspace-bookmarks cache, re-initialize the
/// bookmarks, invalidate the bookmark containers — in EXACT order
/// (probe P1a/P1b). The closure is registered for the
/// "workspace-bookmarks-updated" observer topic (:191, host-side)
/// and removed on window unload (:203-212, host-side); the
/// `async`/`await` models as the sequential chain (the seam is
/// synchronous — the host owns the await).
pub fn observer_function(
    delete_bookmarks_cache: impl FnOnce(),
    initialize_workspace_bookmarks: impl FnOnce(),
    invalidate_bookmark_containers: impl FnOnce(),
) {
    // JS: delete this._workspaceBookmarksCache;
    delete_bookmarks_cache();
    // JS: await this.#initializeWorkspaceBookmarks();
    initialize_workspace_bookmarks();
    // JS: this._invalidateBookmarkContainers();
    invalidate_bookmark_containers();
}

/// Clean-room `log(...args)` (`ZenSpaceManager.mjs:219-224`, Q2635):
/// the debug logger — the `#canDebug` guard; when enabled,
/// `console.debug` fires with the VERBATIM prefix
/// `"[gZenWorkspaces]:"` (trailing colon) followed by the SPREAD
/// args in order (probe P2a-P2e: disabled → silence; empty args →
/// prefix only). The console is the host seam. NOTE: deliberately
/// NOT flat re-exported — the name collides with the common
/// module's flat re-export (`log` from `pgo_training`,
/// `src/zen/common/mod.rs:41`) and `zen/mod.rs` glob-re-exports
/// both modules; canonical path
/// `zen::spaces::manager_getters::log` (B121 `handle_event`
/// precedent).
pub fn log(can_debug: bool, args: &[&str], emit: impl FnOnce(Vec<String>)) {
    // JS: if (this.#canDebug) {
    //       console.debug(`[gZenWorkspaces]:`, ...args);
    //     }
    if can_debug {
        // JS: the template literal prefix — VERBATIM (trailing colon).
        let mut payload = vec!["[gZenWorkspaces]:".to_string()];
        // JS: `...args` — the spread preserves the argument order.
        payload.extend(args.iter().map(|&arg| arg.to_string()));
        emit(payload);
    }
}

/// Clean-room `get isChangingWorkspace()` (`ZenSpaceManager.mjs:755-757`,
/// Q2672): the in-changing-workspace field read —
/// `return this.#inChangingWorkspace;`. Raw bool passthrough
/// (probe P4a-P4c): the getter performs NO validation and NO
/// caching — the write side (the change-workspace flow) owns the
/// semantics. The field read is the seam, named after the private
/// field it reads.
pub fn is_changing_workspace(read_in_changing_workspace: impl FnOnce() -> bool) -> bool {
    // JS: return this.#inChangingWorkspace;
    read_in_changing_workspace()
}

/// Clean-room `get currentWindowIsSyncing()`
/// (`ZenSpaceManager.mjs:778-784`, Q2675): the sync-state triple
/// conjunction — NOT the "zen-unsynced-window" attribute AND the
/// startup-sync flag STRICTLY different from "unsynced" AND NOT
/// private (probe P5a-P5g: each leg blocks alone; an undefined
/// flag passes — `undefined !== "unsynced"`; case-strict —
/// "Unsynced" passes). The attribute name and the flag value are
/// VERBATIM and live IN the port. Consumer:
/// `private_window_or_disabled` (Q2676, B119) — P7a/P7b.
pub fn current_window_is_syncing(
    has_attribute: impl FnOnce(&str) -> bool,
    startup_sync_flag: Option<&str>,
    is_private_window: bool,
) -> bool {
    // JS: return (
    //       !document.documentElement.hasAttribute("zen-unsynced-window") &&
    //       window._zenStartupSyncFlag !== "unsynced" &&
    //       !this.isPrivateWindow
    //     );
    !has_attribute("zen-unsynced-window")
        && startup_sync_flag != Some("unsynced")
        && !is_private_window
}

/// Clean-room `get workspaceEnabled()` (`ZenSpaceManager.mjs:790-792`,
/// Q2677): the workspaces-enabled gate —
/// `this.shouldHaveWorkspaces && !window.closed`. The double
/// conjunction (probe P6a-P6d): a disabled feature OR a closed
/// window blocks. The `shouldHaveWorkspaces` fact is SHARED with
/// `private_window_or_disabled` (Q2676) — P7c. The window-closed
/// read is the seam.
pub fn workspace_enabled(should_have_workspaces: bool, window_closed: bool) -> bool {
    // JS: return this.shouldHaveWorkspaces && !window.closed;
    should_have_workspaces && !window_closed
}
