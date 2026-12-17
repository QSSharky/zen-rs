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
