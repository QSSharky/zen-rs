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
//!
//! B122 extended the file with the state-getter family, B123 with
//! the workspace-lookup family, B125 with the lifecycle &
//! session-restore family (the workspace element creation pair,
//! the fragment-cache getter and the insertion anchor — joining
//! the Q2658/Q2659 session-restore ports — and the initial-tab
//! marker). Original: `src/zen/spaces/ZenSpaceManager.mjs`
//! (:483-490, :492-499, :565-573, :613-621, :1175-1186).
//!
//! B216 extended the file with the constant-contract pair (the
//! event dispatch and the essentials-position reset —
//! `#fireSpaceUIUpdate` :2813 and `resetEssentialsPosition` :2295).
//! Original: `src/zen/spaces/ZenSpaceManager.mjs`
//! (:2295-2301, :2813-2820). The canonical `fire_space_uiupdate`
//! carries the precheck tokenizer's collapsed UI+Update token.
//!
//! B217 extended the file with the tab-list pair (the unconditional
//! push with the glance branch and the exclude filter —
//! `#pushTabAndGlance` :3538 and `getTabsToExclude` :3427).
//! Original: `src/zen/spaces/ZenSpaceManager.mjs`
//! (:3427-3439, :3538-3546).
//!
//! B218 extended the file with the invalidation & propagation pair
//! (the bookmark-menu invalidation and the workspace-data
//! propagation — `_invalidateBookmarkContainers` :2828 and
//! `#propagateWorkspaceData` :1556). Original:
//! `src/zen/spaces/ZenSpaceManager.mjs`
//! (:1556-1566, :2828-2837). The canonical
//! `invalidate_bookmark_containers` carries the precheck tokenizer's
//! stripped leading underscore.
//!
//! B219 extended the file with the setup pair (the AppCommand
//! listener registration and the context-menu command disabling —
//! `#setupAppCommandHandlers` :629 and
//! `#initializeWorkspaceTabContextMenus` :3348). Original:
//! `src/zen/spaces/ZenSpaceManager.mjs`
//! (:629-642, :3348-3362).
//!
//! B220 extended the file with the tab-ops pair (the guarded
//! unpinned-tab deletion and the context-menu container-tab
//! mutation — `#deleteAllUnpinnedTabsInWorkspace` :1750 and
//! `contextChangeContainerTab` :3253). Original:
//! `src/zen/spaces/ZenSpaceManager.mjs`
//! (:1750-1763, :3253-3265).
//!
//! B221 extended the file with the gate pair (the pref-gated
//! post-load initialization and the cached availability predicate —
//! `#afterLoadInit` :226 and `get shouldHaveWorkspaces` :759).
//! Original: `src/zen/spaces/ZenSpaceManager.mjs`
//! (:226-238, :759-772).
//!
//! B222 extended the file with the move pair (the tab adoption
//! into a space and the context-menu tab-to-workspace move —
//! `adoptTabIntoSpace` :1822 and `changeTabWorkspace` :3364).
//! Original: `src/zen/spaces/ZenSpaceManager.mjs`
//! (:1822-1839, :3364-3377).
//!
//! B223 extended the file with the scan pair (the session-restore
//! fragment flush and the visible-tabs counter —
//! `flushSessionRestoreFragments` :579 and `visibleTabsFound`
//! :3032). Original: `src/zen/spaces/ZenSpaceManager.mjs`
//! (:579-596, :3032-3048).
//!
//! B224 extended the file with the padding/delete pair (the
//! padding-top updater and the workspace removal —
//! `updatePaddingTopOnTabs` :2133 and `removeWorkspace` :1502).
//! Original: `src/zen/spaces/ZenSpaceManager.mjs`
//! (:2133-2155, :1502-1521).

use super::Workspace;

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

/// Clean-room `get pinnedTabsContainer()` (`ZenSpaceManager.mjs:302-307`,
/// Q2640): the pinned-tabs container gate — when workspaces are
/// DISABLED or the tabs strip is UNINITIALIZED, the fallback
/// `document.getElementById("pinned-tabs-container")` (the
/// VERBATIM literal, hyphenated — probe P1e); otherwise the active
/// workspace element's container (`activeWorkspaceElement?
/// .pinnedTabsContainer`, the `?.` — undefined without an active
/// element, P1d). The `||` gate SHORT-CIRCUITS (P1f). Element
/// handles are u64 (the manager_getters convention); the DOM read
/// is the seam.
pub fn pinned_tabs_container(
    workspace_enabled: bool,
    has_initialized_tabs_strip: bool,
    get_element_by_id: impl FnOnce(&str) -> Option<u64>,
    active_pinned_tabs_container: Option<u64>,
) -> Option<u64> {
    // JS: if (!this.workspaceEnabled || !this._hasInitializedTabsStrip) {
    if !workspace_enabled || !has_initialized_tabs_strip {
        // JS: return document.getElementById("pinned-tabs-container");
        // JS: the id — VERBATIM (hyphenated).
        return get_element_by_id("pinned-tabs-container");
    }
    // JS: return this.activeWorkspaceElement?.pinnedTabsContainer;
    active_pinned_tabs_container
}

/// The `workspaceElement` input discriminator (Q2647): a STRING id
/// passes through to the DOM read; a non-string (a workspace
/// OBJECT) contributes its `.uuid` — the `?.` chain yields
/// undefined for a null/uuid-less object (probe P2c/P2d).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkspaceIdInput {
    /// `typeof workspaceId === "string"` — the id itself.
    Id(String),
    /// Non-string object — `workspaceId?.uuid` (None = undefined).
    ObjectUuid(Option<String>),
}

/// Clean-room `workspaceElement(workspaceId)`
/// (`ZenSpaceManager.mjs:338-343`, Q2647): the element lookup with
/// the TYPEOF guard — a string id passes through; anything else
/// reads `.uuid` off it (`?.` — undefined possible, P2c/P2d); the
/// resolved value goes to `document.getElementById` (probe P2a/P2b).
/// The DOM read is the seam (the resolved-undefined case reaches it
/// as None — the host maps it to null).
pub fn workspace_element(
    workspace_id: WorkspaceIdInput,
    get_element_by_id: impl FnOnce(Option<String>) -> Option<u64>,
) -> Option<u64> {
    // JS: if (typeof workspaceId !== "string") {
    //       workspaceId = workspaceId?.uuid;
    //     }
    let resolved = match workspace_id {
        WorkspaceIdInput::Id(id) => Some(id),
        WorkspaceIdInput::ObjectUuid(uuid) => uuid,
    };
    // JS: return document.getElementById(workspaceId);
    get_element_by_id(resolved)
}

/// Clean-room `getWorkspaceFromId(id)` (`ZenSpaceManager.mjs:798-804`,
/// Q2679): the workspace lookup by uuid — `getWorkspaces().find(w
/// => w.uuid === id)` inside try/catch. The find predicate is the
/// port's substance: STRICT `===` equality (case-sensitive, probe
/// P3c). QUIRK: the no-match leg yields `undefined` (Array.find)
/// while the catch leg yields `null` — both falsy, folded into
/// None (P3b/P3d/P3e). The getWorkspaces call may throw (the
/// Result seam); the DOM-free lookup is total otherwise.
pub fn get_workspace_from_id(
    id: &str,
    load_workspaces: impl FnOnce() -> Result<Vec<Workspace>, ()>,
) -> Option<Workspace> {
    // JS: try {
    //        return this.getWorkspaces().find(workspace => workspace.uuid === id);
    match load_workspaces() {
        Ok(workspaces) => workspaces
            .into_iter()
            // JS: workspace.uuid === id — STRICT equality.
            .find(|workspace| workspace.uuid == id),
        // JS:      } catch {
        //            return null;
        // JS: the catch leg — null (falsy, folded into None).
        Err(()) => None,
    }
}

/// The CLI-resolution candidate (Q2680): the workspace shape the
/// find predicate reads — the uuid (strict leg) and the optional
/// name (case-folded leg; None = the `?.` undefined).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliWorkspaceCandidate {
    pub uuid: String,
    pub name: Option<String>,
}

/// Clean-room `resolveWorkspaceFromCLIString(value, lieToMe)`
/// (`ZenSpaceManager.mjs:806-822`, Q2680): the CLI-string
/// resolution — the falsy-value guard (`!value` — for a string,
/// only the empty string; probe P4a); then inside try/catch,
/// `getWorkspaces(lieToMe)` (the lieToMe flag PASSES THROUGH to
/// the loader — P4h) and the find with the TWO-LEG predicate:
/// `uuid === value` STRICT (P4b) OR `name?.toLowerCase() ===
/// value.toLowerCase()` case-folded BOTH sides (P4c/P4d; a
/// uuid-less name falls to the uuid leg — P4e). The no-match leg
/// `|| null` and the catch leg both fold into None (P4f/P4g).
/// JS recomputes `value.toLowerCase()` per candidate — the port
/// computes it once (pure, observationally identical). NAMING:
/// the port name FOLLOWS the audit canonical form — the acronym
/// "CLI" stays fused ("..._clistring", the B086 precedent:
/// `get_jsonpos`/`get_svgurl`; QUESTIONS.md B086 — canonical_name
/// splits only lower→Upper boundaries).
pub fn resolve_workspace_from_clistring(
    value: &str,
    lie_to_me: bool,
    load_workspaces: impl FnOnce(bool) -> Result<Vec<CliWorkspaceCandidate>, ()>,
) -> Option<CliWorkspaceCandidate> {
    // JS: if (!value) { return null; }
    // JS: for a string the only falsy value is "".
    if value.is_empty() {
        return None;
    }
    // JS: try {
    //        const workspaces = this.getWorkspaces(lieToMe);
    let workspaces = match load_workspaces(lie_to_me) {
        Ok(workspaces) => workspaces,
        // JS:      } catch { return null; }
        Err(()) => return None,
    };
    // JS: return (
    //        workspaces.find(
    //          workspace =>
    //            workspace.uuid === value ||
    //            workspace.name?.toLowerCase() === value.toLowerCase()
    //        ) || null
    //      );
    let value_lower = value.to_lowercase();
    workspaces.into_iter().find(|workspace| {
        // JS: workspace.uuid === value — STRICT.
        workspace.uuid == value
            // JS: workspace.name?.toLowerCase() === value.toLowerCase()
            // JS: the `?.` — an absent name fails the leg.
            || workspace
                .name
                .as_deref()
                .is_some_and(|name| name.to_lowercase() == value_lower)
    })
}

/// The session-store row (Q2682): the SPREAD copy of the workspace
/// (`{ ...space }` — the known fields) augmented with
/// `hasCollapsedPinnedTabs` WHEN the element exists (the
/// augmentation leg; None = the property stays ABSENT — probe
/// P5a/P5b).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionStoreSpace {
    pub uuid: String,
    pub container_tab_id: usize,
    pub has_collapsed_pinned_tabs: Option<bool>,
}

/// Clean-room `getWorkspacesForSessionStore()`
/// (`ZenSpaceManager.mjs:834-846`, Q2682): the session-store
/// serialization — load the spaces (`getWorkspaces()`), then per
/// space: a SPREAD COPY (`{ ...space }` — the original untouched,
/// probe P5f), the element lookup by uuid (`this.workspaceElement
/// (space.uuid)`), and WHEN the element exists, the
/// `hasCollapsedPinnedTabs` augmentation (the Q2534 getter's fact,
/// P6d). Iteration ORDER is preserved (P5d); an empty cache yields
/// `[]` (P5e). The element seam returns None for a missing
/// element (the falsy `if (element)` leg).
pub fn get_workspaces_for_session_store(
    load_spaces: impl FnOnce() -> Vec<Workspace>,
    element_collapsed_flag: impl Fn(&str) -> Option<bool>,
) -> Vec<SessionStoreSpace> {
    // JS: const spaces = this.getWorkspaces();
    let spaces = load_spaces();
    // JS: let spacesForSS = [];
    let mut spaces_for_ss = Vec::new();
    // JS: for (const space of spaces) {
    for space in spaces {
        // JS: let newSpace = { ...space };
        let mut new_space = SessionStoreSpace {
            uuid: space.uuid,
            container_tab_id: space.container_tab_id,
            // JS: the spread copies the workspace fields; the
            // element flag is ABSENT until the augmentation.
            has_collapsed_pinned_tabs: None,
        };
        // JS: const element = this.workspaceElement(space.uuid);
        // JS: if (element) {
        //        newSpace.hasCollapsedPinnedTabs = element.hasCollapsedPinnedTabs;
        //      }
        new_space.has_collapsed_pinned_tabs = element_collapsed_flag(&new_space.uuid);
        // JS: spacesForSS.push(newSpace);
        spaces_for_ss.push(new_space);
    }
    // JS: return spacesForSS;
    spaces_for_ss
}

// ---- B125: lifecycle & session-restore family ----

/// Clean-room `#createWorkspaceElement(workspace)`
/// (`ZenSpaceManager.mjs:483-490`, Q2654): the workspace element
/// creation — `document.createXULElement("zen-workspace")` with
/// the tag VERBATIM (P1a); `workspaceWrapper.id =
/// workspace.uuid` (property assignment, P1a); `active = true`
/// ONLY under the STRICT `this.activeWorkspace ===
/// workspace.uuid` comparison (P1b) — on a mismatch or a null
/// active workspace the attribute stays ABSENT (NOT false,
/// P1c/P1d); `"" === ""` IS a match (P1e). The element creation,
/// the id assignment and the active assignment are seams; the
/// comparison is the port's own logic. The `active_workspace`
/// input mirrors the Q2670 getter (None = null/undefined).
pub fn create_workspace_element(
    workspace_uuid: &str,
    active_workspace: Option<&str>,
    create_xul_element: impl FnOnce(&str) -> u64,
    set_id: impl FnOnce(u64, &str),
    set_active: impl FnOnce(u64),
) -> u64 {
    // JS: const workspaceWrapper =
    //       document.createXULElement("zen-workspace");
    let workspace_wrapper = create_xul_element("zen-workspace");
    // JS: workspaceWrapper.id = workspace.uuid;
    set_id(workspace_wrapper, workspace_uuid);
    // JS: if (this.activeWorkspace === workspace.uuid) {
    //       workspaceWrapper.active = true;
    //     }
    if active_workspace == Some(workspace_uuid) {
        set_active(workspace_wrapper);
    }
    // JS: return workspaceWrapper;
    workspace_wrapper
}

/// Clean-room `#createWorkspaceTabsSection(workspace, tabs = [])`
/// (`ZenSpaceManager.mjs:492-499`, Q2655): the tabs-section
/// creation — the element via the Q2654 family member (P6a: the
/// id/active legs apply), appended into
/// `document.getElementById("tabbrowser-arrowscrollbox")` — the
/// selector takes the id WITHOUT the hash (P2b — contrast the
/// Q2543 `querySelector("#...")`), then
/// `#organizeTabsToWorkspaceSections(workspace, workspaceWrapper,
/// tabs)` (the Q2656 row — a seam) under the `tabs = []` DEFAULT
/// parameter (P2c), then `workspaceWrapper.checkPinsExistence()`.
/// The effect ORDER is pinned (P2a: create → getById → append →
/// organize → checkPins). The getElementById null leg (appendChild
/// would throw) is OUT OF SCOPE — the seam is total by contract.
// The argument count is the seam count (the original's four
// collaborators + the workspace inputs) — the update_ops.rs
// precedent for seam-heavy ports.
#[allow(clippy::too_many_arguments)]
pub fn create_workspace_tabs_section(
    workspace_uuid: &str,
    active_workspace: Option<&str>,
    tabs: Option<&[u64]>,
    create_xul_element: impl FnOnce(&str) -> u64,
    set_id: impl FnOnce(u64, &str),
    set_active: impl FnOnce(u64),
    get_arrowscrollbox: impl FnOnce(&str) -> u64,
    append_child: impl FnOnce(u64, u64),
    organize_tabs: impl FnOnce(&str, u64, &[u64]),
    check_pins_existence: impl FnOnce(u64),
) {
    // JS: const workspaceWrapper = this.#createWorkspaceElement(workspace);
    let workspace_wrapper = create_workspace_element(
        workspace_uuid,
        active_workspace,
        create_xul_element,
        set_id,
        set_active,
    );
    // JS: document
    //       .getElementById("tabbrowser-arrowscrollbox")
    //       .appendChild(workspaceWrapper);
    let arrowscrollbox = get_arrowscrollbox("tabbrowser-arrowscrollbox");
    append_child(arrowscrollbox, workspace_wrapper);
    // JS: this.#organizeTabsToWorkspaceSections(workspace, workspaceWrapper, tabs);
    // JS: the `tabs = []` default parameter (P2c).
    let tabs = tabs.unwrap_or(&[]);
    organize_tabs(workspace_uuid, workspace_wrapper, tabs);
    // JS: workspaceWrapper.checkPinsExistence();
    check_pins_existence(workspace_wrapper);
}

/// Clean-room `getSessionRestoreFragment(aTabData)`
/// (`ZenSpaceManager.mjs:565-573`, Q2660): the fragment cache —
/// the container resolved by `#sessionRestoreContainer` (the Q2662
/// row, P6b — the caller-side input here); the Map get; the
/// `!fragment` falsy check — a DocumentFragment object is ALWAYS
/// truthy, so the falsy leg is the same as the Map miss (undefined, P3d); on
/// the miss `document.createDocumentFragment()` +
/// `set(container, fragment)` (P3a); the hit returns the cached
/// fragment with NO create and NO set (P3b/P3c — one fragment per
/// container). The store is the seam (Some = present, None = miss;
/// the handle value itself is never truthiness-tested — contrast
/// the JS falsy check on an always-truthy object).
pub fn get_session_restore_fragment(
    container: u64,
    get_fragment: impl FnOnce(u64) -> Option<u64>,
    create_document_fragment: impl FnOnce() -> u64,
    set_fragment: impl FnOnce(u64, u64),
) -> u64 {
    // JS: let fragment = this.#sessionRestoreFragments.get(container);
    // JS: if (!fragment) { ... } — a fragment object is ALWAYS
    // truthy: the falsy leg is the same as the Map miss (P3d).
    // JS: return fragment; — the match IS the return expression.
    match get_fragment(container) {
        // JS: the truthy cached fragment — returned as-is (P3b).
        Some(fragment) => fragment,
        // JS: the miss — create + cache + return (P3a).
        None => {
            // JS: fragment = document.createDocumentFragment();
            let fragment = create_document_fragment();
            // JS: this.#sessionRestoreFragments.set(container, fragment);
            set_fragment(container, fragment);
            fragment
        }
    }
}

/// Clean-room `#sessionRestoreAnchor(aContainer)`
/// (`ZenSpaceManager.mjs:613-621`, Q2663): the insertion anchor —
/// the essentials container gets NULL (P4a: essentials are shared
/// between spaces, so a restore only ever ADDS to what is already
/// there); every other section gets `firstChild` (P4c: the
/// restored tabs go in FRONT of whatever the window started with —
/// the startup tab belongs at the end). BOTH legs can yield null —
/// an empty section's firstChild is null (P4d; the
/// insertBefore(fragment, null) append is host-side). The class
/// literal "zen-essentials-container" is VERBATIM (P4b). The
/// anchor feeds the Q2661 flush `insertBefore` (family note).
pub fn session_restore_anchor(
    container: u64,
    class_list_contains: impl FnOnce(u64, &str) -> bool,
    first_child: impl FnOnce(u64) -> Option<u64>,
) -> Option<u64> {
    // JS: if (aContainer.classList.contains("zen-essentials-container")) {
    if class_list_contains(container, "zen-essentials-container") {
        // JS: return null;
        return None;
    }
    // JS: return aContainer.firstChild;
    first_child(container)
}

/// Clean-room `handleInitialTab(tab, isEmpty)`
/// (`ZenSpaceManager.mjs:1175-1186`, Q2689): the initial-tab
/// marking — the DISJUNCTION guard (`gZenUIManager.testingEnabled
/// || !this.workspaceEnabled` → early return, P5a/P5b; the second
/// leg mirrors the Q2677 workspace_enabled B122 sibling, P6c; the
/// testingEnabled flag is the ambient global — a parameter); the
/// isEmpty leg marks `tab._markedForReplacement = true` + stores
/// `_tabToRemoveForEmpty` (P5c); the else leg stores `_initialTab`
/// and sets `_veryPossiblyEmpty = isEmpty` — THE QUIRK: inside the
/// else leg isEmpty is FALSY, so the field receives the falsy
/// value as-is (P5d/P5e — the port's bool domain collapses falsy
/// to false). The cleanup (:1014 — separate row) deletes both
/// fields later (P6d). The tab handle and the field stores are
/// seams; the guard and the branch are the port's own logic.
// The argument count is the seam count (the two guard flags + the
// four field stores) — the update_ops.rs precedent for
// seam-heavy ports.
#[allow(clippy::too_many_arguments)]
pub fn handle_initial_tab(
    tab: u64,
    is_empty: bool,
    testing_enabled: bool,
    workspace_enabled: bool,
    mark_for_replacement: impl FnOnce(u64),
    set_tab_to_remove_for_empty: impl FnOnce(u64),
    set_initial_tab: impl FnOnce(u64),
    set_very_possibly_empty: impl FnOnce(u64, bool),
) {
    // JS: if (gZenUIManager.testingEnabled || !this.workspaceEnabled) {
    //       return;
    //     }
    if testing_enabled || !workspace_enabled {
        return;
    }
    // JS: if (isEmpty) {
    if is_empty {
        // JS: tab._markedForReplacement = true;
        mark_for_replacement(tab);
        // JS: this._tabToRemoveForEmpty = tab;
        set_tab_to_remove_for_empty(tab);
    } else {
        // JS: this._initialTab = tab;
        set_initial_tab(tab);
        // JS: this._initialTab._veryPossiblyEmpty = isEmpty;
        // JS: THE QUIRK — in the else leg isEmpty is falsy (P5d);
        // the port's bool domain assigns false.
        set_very_possibly_empty(tab, is_empty);
    }
}

// --- B192: the workspace-state-query family (ZenSpaceManager.mjs
// --- :1523-1554) — Q2701/Q2702/Q2703/Q2705 (size 3/3/3/6).

/// Clean-room port: the active-workspace predicate
/// (`isWorkspaceActive(workspace)`,
/// `src/zen/spaces/ZenSpaceManager.mjs:1523-1525`, Q2701 — size 3):
/// `return workspace.uuid === this.activeWorkspace;` — STRICT
/// equality (probe P1: the strict-equality pins — a null/undefined
/// uuid vs the string active workspace → FALSE (`null === ""` is
/// false — the fold-to-bool trap the `Option<&str>` model avoids);
/// empty-vs-empty → TRUE (`"" === ""`); the operand MIRROR (the
/// :486 consumer `this.activeWorkspace === workspace.uuid`) answers
/// identically — `===` is symmetric, probe AS). The uuid travels as
/// `Option<&str>` (None = null/undefined); `activeWorkspace` is
/// ALWAYS a string — the field initialises to "" (:63) and the
/// setter (:740-752) coerces any non-matching write to
/// `spaces[0]?.uuid || ""` — so the `&str` model is total (None
/// never equals a Some, probe P1). Consumer mirror: :486.
#[must_use]
pub fn is_workspace_active(workspace_uuid: Option<&str>, active_workspace: &str) -> bool {
    // JS: return workspace.uuid === this.activeWorkspace;
    workspace_uuid.is_some_and(|uuid| uuid == active_workspace)
}

/// Clean-room port: the active-workspace accessor
/// (`getActiveWorkspace()`,
/// `src/zen/spaces/ZenSpaceManager.mjs:1527-1529`, Q2702 — size 3):
/// `return this.getActiveWorkspaceFromCache();` — PURE delegation
/// to the Q2678 cache lookup (DONE — its own port; the workspace
/// handle is `Option<u64>` — the manager_getters convention, the
/// Q2651/Q2653 seams carry the SAME shape). EXACTLY ONE delegate
/// call per invocation; the answer passes through unchanged
/// (probe P2: the undefined/null cache answers included).
#[must_use]
pub fn get_active_workspace(
    get_active_workspace_from_cache: impl FnOnce() -> Option<u64>,
) -> Option<u64> {
    // JS: return this.getActiveWorkspaceFromCache();
    get_active_workspace_from_cache()
}

/// Clean-room port: the workspace-icon presence predicate
/// (`workspaceHasIcon(workspace)`,
/// `src/zen/spaces/ZenSpaceManager.mjs:1531-1533`, Q2703 — size 3):
/// `return workspace.icon && workspace.icon !== "";` — the &&
/// truthiness conjunction. QUIRK (probe P3): the RAW JS answer is
/// the FALSY OPERAND ITSELF for falsy icons (null → null, "" → "")
/// and `true` for non-empty ones; the observed consumer
/// `getWorkspaceIcon` (:1535-1546, Q2704 — NOT_STARTED, s=13)
/// reads it in BOOLEAN context ONLY (`if (this.workspaceHasIcon
/// (workspace))` — :1536), so the port folds the answer to `bool`
/// — truthiness-EQUIVALENT for EVERY JS icon value (the module's
/// fold precedent, B118: string|null → u64 with null/empty → 0).
/// Whitespace " " is TRUTHY (probe P3 — `" " !== ""` → true).
#[must_use]
pub fn workspace_has_icon(icon: Option<&str>) -> bool {
    // JS: return workspace.icon && workspace.icon !== "";
    icon.is_some_and(|s| !s.is_empty())
}

/// Clean-room port: the containers-visibility getter
/// (`get shouldShowContainers()`,
/// `src/zen/spaces/ZenSpaceManager.mjs:1549-1554`, Q2705 — size 6):
/// `this.currentWindowIsSyncing &&
/// Services.prefs.getBoolPref("privacy.userContext.ui.enabled")` —
/// the conjunction of the Q2675 sync-state getter (DONE — its own
/// port, bool; the operand is the host-side getter VALUE) and the
/// userContext pref read. SHORT-CIRCUIT (probe P4: the pref is
/// NEVER read when syncing is false). The pref key is VERBATIM
/// and lives IN the port (the seam receives it — the B115/B118
/// literal precedent; the media `enable` set-bool seam precedent).
pub fn should_show_containers(
    current_window_is_syncing: bool,
    get_bool_pref: impl FnOnce(&str) -> bool,
) -> bool {
    // JS: return (
    //       this.currentWindowIsSyncing &&
    //       Services.prefs.getBoolPref("privacy.userContext.ui.enabled")
    //     );
    current_window_is_syncing && get_bool_pref("privacy.userContext.ui.enabled")
}

// --- B193: the lifecycle family (ZenSpaceManager.mjs :774/:1220/:1953/
// --- :2008/:2014) — Q2674/Q2691/Q2724/Q2727/Q2729 (size 3/7/4/5/3).

/// Clean-room port: the private-window getter
/// (`get isPrivateWindow()`,
/// `src/zen/spaces/ZenSpaceManager.mjs:774-776`, Q2674 — size 3):
/// `return PrivateBrowsingUtils.isWindowPrivate(window);` — ONE
/// ambient FFI delegation (PrivateBrowsingUtils — the module-level
/// ambient global; the `window` argument is host-side). The FFI
/// read is the seam (named after the call). EXACTLY ONE call per
/// invocation; the answer passes through unchanged (probe P1).
/// Consumers: `current_window_is_syncing` (Q2675 — the bool
/// operand) and `should_close_window` (Q2691 — the compound leg).
#[must_use]
pub fn is_private_window(is_window_private: impl FnOnce() -> bool) -> bool {
    // JS: return PrivateBrowsingUtils.isWindowPrivate(window);
    is_window_private()
}

/// Clean-room port: the window-close gate
/// (`shouldCloseWindow()`,
/// `src/zen/spaces/ZenSpaceManager.mjs:1220-1226`, Q2691 — size 7):
/// `!window.toolbar.visible ||
/// Services.prefs.getBoolPref("browser.tabs.closeWindowWithLastTab")
/// || (this.privateWindowOrDisabled && !this.isPrivateWindow)` —
/// the THREE-leg disjunction, SHORT-CIRCUIT left-to-right (probe
/// P5: a true leg blocks the rest — the pref is NEVER read when
/// the toolbar is hidden (0 reads); the compound leg is never
/// built when the pref is true). The pref key is VERBATIM and
/// lives IN the port (the seam receives it — the B115/B118
/// literal precedent). The compound leg composes the Q2676
/// `private_window_or_disabled` and Q2674 `is_private_window`
/// VALUES (host-side inputs — the ports' bool domain); the
/// `!`-operand of leg 1 is a boolean context → the fold to bool
/// is exact (consumer :1288 — ternary, boolean context).
pub fn should_close_window(
    window_toolbar_visible: bool,
    get_bool_pref: impl FnOnce(&str) -> bool,
    private_window_or_disabled: bool,
    is_private_window: bool,
) -> bool {
    // JS: return (
    //       !window.toolbar.visible ||
    //       Services.prefs.getBoolPref("browser.tabs.closeWindowWithLastTab") ||
    //       (this.privateWindowOrDisabled && !this.isPrivateWindow)
    //     );
    !window_toolbar_visible
        || get_bool_pref("browser.tabs.closeWindowWithLastTab")
        || (private_window_or_disabled && !is_private_window)
}

/// Clean-room port: the workspace-id switch entry
/// (`async changeWorkspaceWithID(workspaceID, ...args)`,
/// `src/zen/spaces/ZenSpaceManager.mjs:1953-1956`, Q2724 — size 4):
/// the TWO-LEG chain — `const workspace = this.getWorkspaceFromId
/// (workspaceID); return await this.changeWorkspace(workspace,
/// ...args);` — the lookup leg (the id: `&str` uuid — the Q2679
/// port precedent; ALL observed call sites pass a uuid: :1398
/// ZenWindowSync, :308 ZenSpaceCreation, :1431 the context-menu
/// item, :1980 — probe P3) then the switch leg (the answer passes
/// through — R generic, the `get_current_essentials_container<R>`
/// precedent; `async`/`await` models as the sequential chain —
/// the seam is synchronous, the host owns the await — the
/// `observer_function` precedent). The variadic TAIL: forwarded
/// as-is — an opaque `&[u64]` handle slice (the manager_getters
/// convention); NO observed call site passes extra args (empty
/// slice at :1398/:308/:1431/:1980 — recorded). The workspace
/// value (incl. undefined — the id-not-found case, probe P3)
/// flows through unchanged.
pub fn change_workspace_with_id<W, R>(
    workspace_id: &str,
    args: &[u64],
    get_workspace_from_id: impl FnOnce(&str) -> Option<W>,
    change_workspace: impl FnOnce(Option<W>, &[u64]) -> R,
) -> R {
    // JS: const workspace = this.getWorkspaceFromId(workspaceID);
    let workspace = get_workspace_from_id(workspace_id);
    // JS: return await this.changeWorkspace(workspace, ...args);
    change_workspace(workspace, args)
}

/// Clean-room port: the switch-animation finisher
/// (`finishSwitchAnimations()`,
/// `src/zen/spaces/ZenSpaceManager.mjs:2008-2012`, Q2727 — size 5):
/// `this.#currentSpaceSwitchContext.animations.forEach(animation
/// => { animation.complete(); });` — the forEach over the context's
/// animation list: EVERY animation gets EXACTLY ONE `complete()`
/// dispatch, in list order (probe P4; empty list → ZERO calls).
/// The inner arrow (`animation => { animation.complete(); }`,
/// :2009 — queue row Q2728) is a LAMBDA line — excluded from this
/// cluster (the easy-cluster head rule; recorded). The context
/// and its animation list are host-side; the animation handles
/// are u64 (the manager_getters convention); the `complete()`
/// leg is the seam. Consumer: `change_workspace` (Q2726 — NS,
/// :1988 calls this first thing).
pub fn finish_switch_animations(animations: &[u64], complete: impl Fn(u64)) {
    // JS: this.#currentSpaceSwitchContext.animations.forEach(
    //       animation => { animation.complete(); });
    for animation in animations {
        complete(*animation);
    }
}

/// Clean-room port: the swipe-animation cancel
/// (`_cancelSwipeAnimation()`,
/// `src/zen/spaces/ZenSpaceManager.mjs:2014-2016`, Q2729 — size 3):
/// `this.#animateTabs(this.getActiveWorkspaceFromCache(), true);`
/// — ONE dispatch: the active-workspace handle (the Q2678 chain —
/// DONE; the `Option<u64>` convention — None = no cached
/// workspace, probe P2) + the VERBATIM literal `true` (the cancel
/// direction — the ONLY argument). The leading-`_` convention is
/// PRESERVED by the port (`_cancel_swipe_animation` — the
/// `_hovering_sidebar` Q2666 precedent; NOTE: the citation path
/// does not fire for underscore-prefixed names — the row is
/// carried by the unique-name path, recorded). The animation leg
/// (`#animateTabs` — Q2743, s=190 complex — NOT ported yet) is
/// the seam; NO return (D2 — the JS statement; probe P2).
pub fn _cancel_swipe_animation(
    get_active_workspace_from_cache: impl FnOnce() -> Option<u64>,
    animate_tabs: impl FnOnce(Option<u64>, bool),
) {
    // JS: this.#animateTabs(this.getActiveWorkspaceFromCache(), true);
    animate_tabs(get_active_workspace_from_cache(), true);
}

// --- B194: the workspace-access family (ZenSpaceManager.mjs :824/:1845/
// --- :1855) + :1944 (change_listeners.rs) — Q2681/Q2718/Q2719/Q2723.

/// Clean-room port: the workspace-list getter
/// (`getWorkspaces(lieToMe = false)`,
/// `src/zen/spaces/ZenSpaceManager.mjs:824-831`, Q2681 — size 9):
/// the TWO-LEG body — the LIE leg (`if (lieToMe)`: the ambient
/// `ChromeUtils.importESModule("resource:///modules/zen/ZenSessionManager
/// .sys.mjs")` + `ZenSessionStore.getClonedSpaces()` — the whole
/// import-and-call chain is ONE host-chained seam (the
/// `open_move_tabs_to_workspace_panel` precedent: importESModule +
/// method call chain host-side; the VERBATIM resource path lives in
/// the doc) — answer passes through BY REFERENCE (probe P1); the
/// CACHE leg (`return [...this._workspaceCache]` — `_workspaceCache`
/// is an ARRAY (`:65`), the spread is a COPY: a NEW vector with the
/// same contents, mutation-isolated — probe P1). The default
/// parameter `lieToMe = false`: 21 call sites pass NO argument
/// (the false leg) — the bool input is TOTAL (the B192 lesson-4
/// totality precedent). Consumers: Q2679 `get_workspace_from_id`,
/// Q2680 `resolve_workspace_from_clistring`, Q2682
/// `get_workspaces_for_session_store` (the load seams).
pub fn get_workspaces(
    lie_to_me: bool,
    get_cloned_spaces: impl FnOnce() -> Vec<Workspace>,
    workspace_cache: &[Workspace],
) -> Vec<Workspace> {
    // JS: if (lieToMe) {
    //       const { ZenSessionStore } = ChromeUtils.importESModule(
    //         "resource:///modules/zen/ZenSessionManager.sys.mjs");
    //       return ZenSessionStore.getClonedSpaces();
    //     }
    if lie_to_me {
        return get_cloned_spaces();
    }
    // JS: return [...this._workspaceCache];
    workspace_cache.to_vec()
}

/// Clean-room port: the adopted-tabs settle
/// (`#settleAdoptedTabs()`,
/// `src/zen/spaces/ZenSpaceManager.mjs:1845-1853`, Q2718 — size 9):
/// the snapshot-then-RESET body — `const adopted =
/// this.#adoptedBeforeSpaces; this.#adoptedBeforeSpaces = [];`
/// (the field reset happens BEFORE the loop — `mem::take` is the
/// exact one-step model, the wave_path precedent; the iteration
/// runs over the SNAPSHOT: a field mutation during the loop does
/// NOT extend it — probe P2 witness). Per pair `(tab, spaceId)`:
/// the predicate `tab.isConnected && !tab.closing` — TWO host-side
/// tab-property reads with the SHORT-CIRCUIT in the port (the
/// disconnected tab NEVER reads `closing` — probe P2; the compound
/// logic is the port's substance, like the Q2679 find predicate);
/// the settleable pair delegates to Q2717 `adopt_tab_into_space`
/// (NS — seam) with the spaceId PASSED THROUGH unchanged (null →
/// None — the `aSpaceId = null` default at :1822; probe P2). The
/// leading-`#` private convention is DROPPED (the B171 precedent);
/// NO return (D2). Consumer: :988 (the window-open path).
pub fn settle_adopted_tabs(
    adopted_before_spaces: &mut Vec<(u64, Option<String>)>,
    mut is_connected: impl FnMut(u64) -> bool,
    mut is_closing: impl FnMut(u64) -> bool,
    mut adopt_tab_into_space: impl FnMut(u64, Option<String>),
) {
    // JS: const adopted = this.#adoptedBeforeSpaces;
    // JS: this.#adoptedBeforeSpaces = [];
    let adopted = std::mem::take(adopted_before_spaces);
    // JS: for (const [tab, spaceId] of adopted) {
    for (tab, space_id) in adopted {
        // JS: if (tab.isConnected && !tab.closing) {
        if is_connected(tab) && !is_closing(tab) {
            // JS: this.adoptTabIntoSpace(tab, spaceId);
            adopt_tab_into_space(tab, space_id);
        }
    }
}

/// Clean-room port: the single-tab workspace move
/// (`moveTabToWorkspace(tab, workspaceID)`,
/// `src/zen/spaces/ZenSpaceManager.mjs:1855-1857`, Q2719 — size 3):
/// the PURE delegation with the single-element wrap —
/// `return this.moveTabsToWorkspace([tab], workspaceID);` — the
/// seam receives EXACTLY `[tab]` (length 1, the probe P3 witness);
/// the id passes through VERBATIM — `&str` TOTAL: every observed
/// call site passes a uuid string (:1923/:2668/:3168/:3187) or
/// `this.activeWorkspace` (:3599 — the field initialises to `""`
/// at :63 and the getter is a transparent read, so undefined is
/// IMPOSSIBLE; the B192 lesson-4 totality precedent); the answer
/// passes through (R generic — the Q2724 precedent; the callee
/// Q2720 returns `true` at :1911, but the port models NO
/// assumption). The callee (Q2720 — NS, s=54) is the seam.
pub fn move_tab_to_workspace<R>(
    tab: u64,
    workspace_id: &str,
    move_tabs_to_workspace: impl FnOnce(&[u64], &str) -> R,
) -> R {
    // JS: return this.moveTabsToWorkspace([tab], workspaceID);
    move_tabs_to_workspace(&[tab], workspace_id)
}

/// Clean-room port: the tab-change gate (`_shouldChangeToTab(aTab)`,
/// `src/zen/spaces/ZenSpaceManager.mjs:2593`, Q2744 — size 3):
/// `return !(aTab?.pinned && aTab?.hasAttribute("pending")) &&
/// !aTab?.closing;` — the optional chains are resolved HOST-side
/// (an absent tab makes every leg falsy — documented wiring), so the
/// port carries the boolean core: the `&&` SHORT-CIRCUIT (pinned
/// falsy → the hasAttribute seam NEVER runs — probe P1 witness) +
/// the VERBATIM attribute name `pending` in the seam call. The
/// leading-`_` convention is KEPT (the module precedent:
/// `_hovering_sidebar` Q2666 / `_cancel_swipe_animation` Q2729 —
/// DONE with the underscore preserved).
pub fn _should_change_to_tab(
    pinned: bool,
    closing: bool,
    has_attribute: impl FnOnce(&str) -> bool,
) -> bool {
    // JS: aTab?.pinned && aTab?.hasAttribute("pending") — the &&
    // short-circuits: pinned falsy (or an absent tab) skips the
    // attribute read entirely.
    let pending = pinned && has_attribute("pending");
    // JS: !(...) && !aTab?.closing — closing falsy (or absent) → true.
    !pending && !closing
}

/// Clean-room port: the background-animating flag setter
/// (`#setAnimatingBackground(animating)` — the leading-`#` private
/// convention DROPPED, B171 — `src/zen/spaces/ZenSpaceManager.mjs:
/// 2157`, Q2735 — size 9): `for (const element of [lazy.
/// browserBackgroundElement, lazy.toolbarBackgroundElement,
/// gNavToolbox]) { element.toggleAttribute("animating-background",
/// animating); }` — the three ambient element handles are resolved
/// HOST-side (the port receives them as the slice — the documented
/// wiring); the port carries the iteration ORDER (probe P2 witness:
/// the handles are toggled in slice order), the VERBATIM attribute
/// name `animating-background` and the SAME animating value on every
/// element. An empty slice → zero toggle calls.
pub fn set_animating_background(
    animating: bool,
    elements: &[u64],
    mut toggle_attribute: impl FnMut(u64, &str, bool),
) {
    // JS: for (const element of [...]) { element.toggleAttribute(...) }
    for &element in elements {
        // JS: toggleAttribute("animating-background", animating) —
        // the attribute literal is VERBATIM; the value is shared.
        toggle_attribute(element, "animating-background", animating);
    }
}

/// Clean-room port: the pinned-tab counter getter (`get
/// pinnedTabCount()`, `src/zen/spaces/ZenSpaceManager.mjs:3589`,
/// Q2784 — size 3): `return this.pinnedTabsContainer.children.length -
/// 1;` — the container children length is the host-side read (the
/// pinned-tabs container resolves host-side; the sibling port
/// `pinned_tabs_container` — Q2672 family); the port carries the
/// `- 1` arithmetic: the JS NUMBER domain keeps the negative edge
/// (length 0 → -1 — probe P3; NOT usize). The host domain is the DOM
/// NodeList length (>= 0) — the i64 output models the JS number
/// without overflow risk for every usize input.
pub fn pinned_tab_count(children_length: usize) -> i64 {
    // JS: children.length - 1 — 0 → -1 (the minus-one edge is
    // observable; the JS number has no unsigned domain).
    children_length as i64 - 1
}

/// Clean-room port: the ctrl-tab fixer (`async #fixCtrlTabBehavior()`
/// — the leading-`#` private convention DROPPED, B171 —
/// `src/zen/spaces/ZenSpaceManager.mjs:2823`, Q2751 — size 4):
/// `ctrlTab.uninit(); ctrlTab.readPref();` — the ambient ctrlTab
/// module's two FFI legs are host-side seams; the port carries the
/// ORDER (probe P4 witness: uninit FIRST, readPref SECOND — the
/// source comment «Intentionally keep it as async!» marks the
/// ASYNCNESS as the call-site wrapper's business; the two legs
/// themselves are plain synchronous calls).
pub fn fix_ctrl_tab_behavior(uninit: impl FnOnce(), read_pref: impl FnOnce()) {
    // JS: ctrlTab.uninit(); — FIRST.
    uninit();
    // JS: ctrlTab.readPref(); — SECOND.
    read_pref();
}

/// Clean-room port: the context-menu share action
/// (`contextShareWorkspace()`, `src/zen/spaces/ZenSpaceManager.mjs:
/// 3293`, Q2768 — size 5): `const workspaceId = this.
/// #contextMenuData?.workspaceId || this.activeWorkspace;
/// gZenShareManager.shareSpace(workspaceId);` — the `||` TRUTHINESS
/// fallback (probe P5: null/undefined/"" fall back to the active
/// workspace; "0" is TRUTHY in JS and wins) with the ambient
/// gZenShareManager.shareSpace leg host-side (the seam receives the
/// resolved id). The `#contextMenuData?.` optional chain resolves
/// host-side (None = the data object is absent).
pub fn context_share_workspace(
    context_menu_workspace_id: Option<String>,
    active_workspace: &str,
    share_space: impl FnOnce(String),
) {
    // JS: this.#contextMenuData?.workspaceId || this.activeWorkspace
    // — || falls back on FALSY (None, empty string); a non-empty id
    // wins (including "0").
    let workspace_id = context_menu_workspace_id
        .filter(|id| !id.is_empty())
        .unwrap_or_else(|| active_workspace.to_string());
    // JS: gZenShareManager.shareSpace(workspaceId);
    share_space(workspace_id);
}

/// Clean-room port: the before-remove tab handler
/// (`handleTabBeforeRemove()`, `src/zen/spaces/ZenSpaceManager.mjs:
/// 1312`, Q2694 — size 9): `if (!this.workspaceEnabled ||
/// !this._isClosingWindow) { return; } document.getElementById(
/// "cmd_closeWindow").doCommand();` — the guard is a pure boolean
/// check (both operands are manager fields — host inputs); when the
/// guard trips, the getElementById + doCommand seams NEVER run
/// (probe P1 witness). The VERBATIM id `cmd_closeWindow` lives in
/// the port. The JS `getElementById(...).doCommand()` chain would
/// throw on a null element — the port models the element as
/// Option (None → doCommand skipped; the host guarantees presence —
/// documented wiring; no panic).
pub fn handle_tab_before_remove(
    workspace_enabled: bool,
    is_closing_window: bool,
    get_element_by_id: impl FnOnce(&str) -> Option<u64>,
    do_command: impl FnOnce(u64),
) {
    // JS: if (!this.workspaceEnabled || !this._isClosingWindow) { return; }
    if !workspace_enabled || !is_closing_window {
        return;
    }
    // JS: document.getElementById("cmd_closeWindow").doCommand(); —
    // the id literal is VERBATIM (hyphenated); the null-chain edge
    // becomes the Option guard (no panic).
    if let Some(element) = get_element_by_id("cmd_closeWindow") {
        // JS: .doCommand() — the second leg of the chain.
        do_command(element);
    }
}

/// Clean-room port: the all-containers resizer
/// (`#updateAllTabsContainers(forAnimation)` — the leading-`#`
/// private convention DROPPED, B171 — `src/zen/spaces/ZenSpaceManager.
/// mjs:3007`, Q2757 — size 6): `this.onPinnedTabsResize(this.
/// #allPinnedContainers().map(container => ({ target: container })),
/// forAnimation);` — the #allPinnedContainers read AND the per-
/// container `{ target }` object construction are host-side (the
/// port receives the resolved container slice); the port carries the
/// ONE-CALL composition: the resize seam receives ALL handles + the
/// flag (probe P2 witness: one call even for an empty slice).
pub fn update_all_tabs_containers(
    containers: &[u64],
    for_animation: bool,
    on_pinned_tabs_resize: impl FnOnce(&[u64], bool),
) {
    // JS: this.onPinnedTabsResize(<mapped targets>, forAnimation) —
    // the map's { target } wrappers resolve host-side.
    on_pinned_tabs_resize(containers, for_animation);
}

/// Clean-room port: the empty-tab flag propagator
/// (`#changeToEmptyTab()` — the leading-`#` private convention
/// DROPPED, B171 — `src/zen/spaces/ZenSpaceManager.mjs:3194`, Q2764
/// — size 8): `const isEmpty = gBrowser.selectedTab.hasAttribute(
/// "zen-empty-tab"); gZenCompactModeManager.sidebar.toggleAttribute(
/// "zen-has-empty-tab", isEmpty); document.documentElement.
/// setAttribute("zen-has-empty-tab", isEmpty);` — the read FIRST
/// (probe P3 order witness: has → toggle → set), then BOTH writes
/// share the SAME isEmpty value; the VERBATIM literals live in the
/// port: `zen-empty-tab` (the read) and `zen-has-empty-tab` (the
/// two writes).
pub fn change_to_empty_tab(
    has_attribute: impl FnOnce(&str) -> bool,
    toggle_sidebar_attribute: impl FnOnce(&str, bool),
    set_document_element_attribute: impl FnOnce(&str, bool),
) {
    // JS: const isEmpty = gBrowser.selectedTab.hasAttribute("zen-empty-tab");
    let is_empty = has_attribute("zen-empty-tab");
    // JS: sidebar.toggleAttribute("zen-has-empty-tab", isEmpty);
    toggle_sidebar_attribute("zen-has-empty-tab", is_empty);
    // JS: document.documentElement.setAttribute("zen-has-empty-tab", isEmpty);
    set_document_element_attribute("zen-has-empty-tab", is_empty);
}

/// Clean-room port: the blur-target finder (`findTabToBlur(tab)`,
/// `src/zen/spaces/ZenSpaceManager.mjs:3314`, Q2770 — size 9):
/// `if ((!tab || !this._shouldChangeToTab(tab) || !gBrowser.tabs.
/// includes(tab)) && this._emptyTab) { return this._emptyTab; }
/// return tab;` — the || CHAIN short-circuits (probe P4 witnesses:
/// an absent tab → NO seam runs; shouldChange false → the includes
/// seam does NOT run); the && right leg (_emptyTab) is a field read
/// (falsy → the empty-tab branch is not taken). The B199
/// `_should_change_to_tab` shape feeds the shouldChange seam
/// (family pair). Returns the empty tab (when needed) or the input
/// tab.
pub fn find_tab_to_blur(
    tab: Option<u64>,
    should_change: impl FnOnce(u64) -> bool,
    tabs_contains: impl FnOnce(u64) -> bool,
    empty_tab: Option<u64>,
) -> Option<u64> {
    // JS: !tab || !this._shouldChangeToTab(tab) || !gBrowser.tabs.includes(tab)
    // — || short-circuits at the first truthy leg.
    let needs_empty = match tab {
        None => true, // the absent tab alone satisfies the chain
        Some(t) => {
            if !should_change(t) {
                true // the second leg truthy — the third leg skipped
            } else {
                !tabs_contains(t)
            }
        }
    };
    // JS: ... && this._emptyTab — the falsy (None) right leg keeps
    // the original tab.
    if needs_empty && empty_tab.is_some() {
        // JS: return this._emptyTab;
        return empty_tab;
    }
    // JS: return tab;
    tab
}

/// Clean-room port: the post-welcome reorganizer
/// (`reorganizeTabsAfterWelcome()`, `src/zen/spaces/ZenSpaceManager.
/// mjs:3593`, Q2785 — size 9): `const children = gBrowser.
/// tabContainer.arrowScrollbox.children; const remainingTabs =
/// Array.from(children).filter(child => gBrowser.isTab(child)); for
/// (const tab of remainingTabs) { this.moveTabToWorkspace(tab, this.
/// activeWorkspace); }` — the children read is host-side (the slice
/// input); the FILTER semantics live in the port (isTab false → the
/// tab is NOT moved — probe P5 witness) in slice order; every moved
/// tab receives the SAME active workspace. The sibling move leg is
/// the established `move_tab_to_workspace` shape (manager_getters).
pub fn reorganize_tabs_after_welcome(
    children: &[u64],
    is_tab: impl Fn(u64) -> bool,
    active_workspace: u64,
    mut move_tab_to_workspace: impl FnMut(u64, u64),
) {
    // JS: Array.from(children).filter(child => gBrowser.isTab(child))
    // then the for-loop — the filter runs per element BEFORE the
    // move (probe P5: only tabs pass).
    for &child in children {
        if is_tab(child) {
            // JS: this.moveTabToWorkspace(tab, this.activeWorkspace);
            move_tab_to_workspace(child, active_workspace);
        }
    }
}

/// Clean-room `_fixIndicatorsNames(workspaces)`
/// (`src/zen/spaces/ZenSpaceManager.mjs:2336-2343`, Q2740 — size 8,
/// SYNC, dom=no ffi=no, easy). The LEADING UNDERSCORE (JS
/// pseudo-private marker) is PRESERVED in the Rust name — the
/// `_should_change_to_tab` (Q2744) / `_hovering_sidebar` (Q2666) /
/// `_cancel_swipe_animation` (Q2729) precedent. The body iterates the
/// workspaces and, per iteration, resolves the element via the
/// `workspaceElement(workspace.uuid)` call — the Q2647 DONE port
/// (`manager_getters.rs:367`, host-wired through the seam — the
/// `update_zap_list` host-wiring precedent) — reads `.indicator`
/// off it through the JS `?.` chain, and hands BOTH the workspace
/// and the indicator to `updateWorkspaceIndicator`. QUIRKS (probe
/// b310_probe.js 21/21 — Node host-language reimplementation):
/// (1) the `?.` SHORT-CIRCUITS — a null/undefined element yields
/// `undefined` WITHOUT calling the indicator read (probe P2/P3;
/// the `and_then` mirror keeps the structure — lesson 48); (2) the
/// UUID VALUE (not the object) rides to `workspaceElement`
/// (probe P6); (3) the WORKSPACE identity rides to
/// `updateWorkspaceIndicator` (probe P7); (4) the update call is
/// UNCONDITIONAL — there is NO skip branch for a missing element
/// or indicator (probe P13/P15); (5) the per-workspace event order
/// is element -> indicator -> update (probe P9); (6) a JS `null`
/// indicator passes VERBATIM (probe P5) — the Rust `Option<u64>`
/// folds null+undefined into None (the LOOSE-guard convention,
/// B258 precedent — the Q2739 consumer `if (!workspaceIndicator)
/// return;` treats both as falsy: observationally identical);
/// (7) falsy uuids ("" / undefined) ride WITHOUT any guard
/// (probe P11/P12) — the `Workspace` carrier (`uuid: String`)
/// assumes the well-formed `getWorkspaces()` output; the
/// defensive undefined-uuid case is outside the carrier domain;
/// (8) the empty list yields zero calls (probe P8). The
/// `update_workspace_indicator` seam is the OPEN §9 entry —
/// closed by the Q2739 `updateWorkspaceIndicator` port (:2303,
/// s32 DOM-heavy: the querySelector/attribute/innerHTML surface —
/// recorded in QUESTIONS «B310»).
pub fn _fix_indicators_names(
    workspaces: &[Workspace],
    mut workspace_element: impl FnMut(&str) -> Option<u64>,
    mut indicator_of: impl FnMut(u64) -> Option<u64>,
    mut update_workspace_indicator: impl FnMut(&Workspace, Option<u64>),
) {
    // JS: for (const workspace of workspaces) { ... }
    for workspace in workspaces {
        // JS: const workspaceIndicator =
        //       this.workspaceElement(workspace.uuid)?.indicator;
        //     — the Q2647 seam (host-wired) then the `?.` indicator
        //     read; `and_then` short-circuits on None (probe P2/P3).
        let element = workspace_element(&workspace.uuid);
        let indicator = element.and_then(&mut indicator_of);
        // JS: this.updateWorkspaceIndicator(workspace, workspaceIndicator);
        //     — UNCONDITIONAL (probe P13).
        update_workspace_indicator(workspace, indicator);
    }
}

/// Clean-room `#allPinnedContainers()`
/// (`src/zen/spaces/ZenSpaceManager.mjs:3014-3025`, Q2758 — size 12,
/// SYNC, dom=no ffi=no). The SIBLING of the B310 `_fix_indicators_names`
/// port — the SAME `workspaceElement(workspace.uuid)?.<field>` chain
/// family over the same workspaces source (the Q2647 DONE element
/// lookup host-wired through the seam). The body collects the
/// truthy `pinnedTabsContainer` of every workspace element and falls
/// back to the manager's OWN `this.pinnedTabsContainer` when nothing
/// was collected. QUIRKS (probe b311_probe.js 17/17 — Node host-
/// language reimplementation): (1) the `?.` SHORT-CIRCUITS — a
/// null/undefined element skips the container read WITHOUT calling
/// it (probe P2; the `and_then` mirror keeps the structure — the
/// B310 precedent); (2) `if (container)` is JS TRUTHINESS — null /
/// undefined containers are SKIPPED (probe P3/P13); the Rust
/// `Option<u64>` folds null+undefined into None (the LOOSE-guard
/// convention, B258 precedent — DOM containers are always truthy:
/// the falsy non-null values 0/""/false are OUTSIDE the domain,
/// host contract); (3) the fallback is decided AFTER the FULL loop
/// (`containers.length` — probe P11) — there is no early return;
/// (4) the fallback is UNCONDITIONAL — `[this.pinnedTabsContainer]`
/// rides VERBATIM even when it is null/undefined (probe P6/P7 —
/// the Q2640 port answers `Option<u64>`, so the parameter keeps
/// the nullability — the B170 «NEVER fabricates a window»
/// precedent); (5) a mixed list (skip in front, collect behind)
/// does NOT trigger the fallback (probe P8); (6) the UUID VALUE
/// (not the object) rides to `workspaceElement` (probe P9);
/// (7) collection order = workspace iteration order (probe P10);
/// (8) the empty workspace list yields the fallback with ZERO
/// element calls (probe P5). The `#` private marker drops in the
/// Rust name (the `#activeWorkspace` -> `active_workspace` Q2670
/// precedent — the `_`-preservation is for the JS `_`-pseudo-
/// private family only).
pub fn all_pinned_containers(
    workspaces: &[Workspace],
    mut workspace_element: impl FnMut(&str) -> Option<u64>,
    mut pinned_tabs_container_of: impl FnMut(u64) -> Option<u64>,
    pinned_tabs_container: Option<u64>,
) -> Vec<Option<u64>> {
    // JS: const containers = [];
    let mut containers: Vec<Option<u64>> = Vec::new();
    // JS: for (const workspace of this.getWorkspaces()) { ... }
    for workspace in workspaces {
        // JS: const container = this.workspaceElement(workspace.uuid)
        //       ?.pinnedTabsContainer;
        //     — the Q2647 seam (host-wired) then the `?.` container
        //     read; `and_then` short-circuits on None (probe P2).
        let element = workspace_element(&workspace.uuid);
        let container = element.and_then(&mut pinned_tabs_container_of);
        // JS: if (container) { containers.push(container); } —
        //     the TRUTHINESS skip.
        if container.is_some() {
            containers.push(container);
        }
    }
    // JS: return containers.length ? containers : [this.pinnedTabsContainer];
    if containers.is_empty() {
        // JS: the UNCONDITIONAL fallback — the value rides VERBATIM
        //     (null/undefined included — probe P6/P7).
        vec![pinned_tabs_container]
    } else {
        containers
    }
}

/// Clean-room `#deleteWorkspaceOwnedTabs(workspaceID)`
/// (`src/zen/spaces/ZenSpaceManager.mjs:1765-1775`, Q2714 — size 11,
/// SYNC, dom=no ffi=no). The leading-`#` private marker DROPS in the
/// Rust name (the B171 / Q2757 `#updateAllTabsContainers` ->
/// `update_all_tabs_containers` precedent — the `_`-preservation is
/// for the JS `_`-pseudo-private family only). The body FILTERS the
/// stored tabs by the three-operand `&&` predicate (the workspace-id
/// `===` match, the essential skip, the empty-tab-without-group skip)
/// and hands the result to `gBrowser.removeTabs` — ONE UNCONDITIONAL
/// call. The attribute-name literals live IN the port (the seam
/// receives them — the `tabbox_children_without_empty` :51-65 B115
/// selector-template precedent). QUIRKS (probe b312_probe.js 22/22 —
/// Node v24 host-language reimplementation): (1) the `&&` CHAIN
/// SHORT-CIRCUITS per operand — a workspace mismatch skips BOTH
/// hasAttribute reads AND the group read (probe P2); (2) `===` is
/// STRICT — a null attribute value NEVER equals the string id
/// (probe P3); (3) the essential skip (cond2 false) means cond3 is
/// never evaluated — the empty-tab read and the group read are
/// skipped (probe P4); (4) an empty tab WITH a group is KEPT (cond3
/// `true && !truthy` = false — probe P6), an empty tab WITHOUT a
/// group is excluded (probe P5); (5) a non-empty tab never reaches
/// the group read (the cond3 first operand short-circuits — probe
/// P7); (6) the collection order = the `allStoredTabs` iteration
/// order (probe P8/P14); (7) `removeTabs` is called EXACTLY ONCE,
/// UNCONDITIONALLY — even for an EMPTY filtered list or an empty
/// input (probe P9/P15); the options object
/// `{ closeWindowWithLastTab: false }` rides VERBATIM — the port
/// seam receives the tab slice only, the literal lives in the
/// host wiring (probe P1b); (8) `allStoredTabs` is read ONCE (the
/// cached getter :3477 — host-extract; the B309 static-getter
/// precedent); (9) falsy workspace ids ("") ride WITHOUT any guard
/// (probe P13) — the host contract supplies the id. The `tab.group`
/// read is a JS PROPERTY (truthiness), not an attribute — the
/// `has_group` seam mirrors it (the LOOSE-guard convention folds
/// undefined into false, B258 precedent).
// The JS form `X && !Y && !(A && !B)` is kept VERBATIM — the De
// Morgan rewrite would be read-order-equivalent but changes the
// expression shape (the short-circuit pins live in the tests —
// the tabs_popup.rs:268 precedent).
#[allow(clippy::nonminimal_bool)]
pub fn delete_workspace_owned_tabs(
    all_stored_tabs: &[u64],
    workspace_id: &str,
    get_attribute: impl Fn(u64, &str) -> Option<String>,
    has_attribute: impl Fn(u64, &str) -> bool,
    has_group: impl Fn(u64) -> bool,
    remove_tabs: impl FnOnce(&[u64]),
) {
    // JS: const tabs = this.allStoredTabs.filter(
    //       tab =>
    //         tab.getAttribute("zen-workspace-id") === workspaceID &&
    //         !tab.hasAttribute("zen-essential") &&
    //         !(tab.hasAttribute("zen-empty-tab") && !tab.group)
    //     );
    let tabs: Vec<u64> = all_stored_tabs
        .iter()
        .copied()
        .filter(|tab| {
            // JS: the attribute names — VERBATIM (B115 precedent);
            //     `===` STRICT — None never equals Some(id) (P3);
            //     the `&&` chain short-circuits per operand (P2/P4).
            get_attribute(*tab, "zen-workspace-id").as_deref() == Some(workspace_id)
                && !has_attribute(*tab, "zen-essential")
                && !(has_attribute(*tab, "zen-empty-tab") && !has_group(*tab))
        })
        .collect();
    // JS: gBrowser.removeTabs(tabs, { closeWindowWithLastTab: false });
    //     — ONE UNCONDITIONAL call (P9/P15); the options literal is
    //     host-side (the seam receives the slice — probe P1b).
    remove_tabs(&tabs);
}

// B372: the unload MIRROR-PAIR (ONE module ZenSpaceManager): Q2715
// unload_workspace (:1777-1797) and Q2716 unload_all_other_workspaces
// (:1798-1810) — the ===/!== MIRROR legs (:1783 vs :1803) over the
// SAME filter shape (3 negative attributes VERBATIM) + the SAME
// gBrowser.explicitUnloadTabs FFI. The DONE anchor Q2714
// delete_workspace_owned_tabs (:1765 — above, the SAME filter
// shape — the design precedent). Appended at the end of the file
// (zero line shift). Clean-room ports; no original code copied.
// Probe: /tmp/opencode/b372_probe.js (16/16).

/// Clean-room port: the workspace-tab unloader
/// (`async unloadWorkspace()`,
/// `src/zen/spaces/ZenSpaceManager.mjs:1777-1797`, Q2715 — size
/// 20): the filter (:1781-1786 — getAttribute «zen-workspace-id»
/// === workspace_id STRICT (null === id is false — the anchor Q2714
/// .as_deref()==Some style) && !«zen-empty-tab» &&
/// !«zen-essential» && !«pending» — VERBATIM names, the order
/// :1783-1785) -> the EARLY return on empty (:1789-1791 — NO log,
/// NO FFI) -> the log delegation (:1793 — «Unloading workspace»
/// VERBATIM + the workspace_id; the DONE Q2635 log port above —
/// INTERNAL delegation, the B367 precedent) -> explicit_unload_tabs
/// (:1795 — the gBrowser.explicitUnloadTabs FFI seam; the JS await
/// rides on the seam — the B366/B369 precedent). The workspace_id
/// resolution (#contextMenuData?.workspaceId || activeWorkspace
/// :1779-1780 — the || falsy collapse) is host-side (the resolved
/// id rides in — the anchor Q2714 precedent). allStoredTabs is
/// caller-owned (the NS Q2779 getter — the host passes the tab
/// list — the anchor shape). Probe b372_probe.js 16/16 (pins
/// W1-W7).
pub fn unload_workspace(
    all_stored_tabs: &[u64],
    workspace_id: &str,
    get_attribute: impl Fn(u64, &str) -> Option<String>,
    has_attribute: impl Fn(u64, &str) -> bool,
    explicit_unload_tabs: impl FnOnce(&[u64]),
    can_debug: bool,
    emit_log: impl FnOnce(Vec<String>),
) {
    // JS :1781-1786 — the filter (the attribute names — VERBATIM,
    // B115 precedent; `===` STRICT — None never equals Some(id),
    // the anchor Q2714 P3; the `&&` chain short-circuits per
    // operand — probe W6).
    let tabs: Vec<u64> = all_stored_tabs
        .iter()
        .copied()
        .filter(|tab| {
            get_attribute(*tab, "zen-workspace-id").as_deref() == Some(workspace_id)
                && !has_attribute(*tab, "zen-empty-tab")
                && !has_attribute(*tab, "zen-essential")
                && !has_attribute(*tab, "pending")
        })
        .collect();
    // JS :1789-1791 — if (tabsToUnload.length === 0) { return; } —
    // the EARLY return: NO log, NO FFI (probe W4).
    if tabs.is_empty() {
        return;
    }
    // JS :1793 — this.log("Unloading workspace", workspaceId); —
    // the INTERNAL delegation to the DONE Q2635 log port (above;
    // the «Unloading workspace» literal VERBATIM; can_debug +
    // emit — the log-port host legs).
    log(can_debug, &["Unloading workspace", workspace_id], emit_log);
    // JS :1795 — await gBrowser.explicitUnloadTabs(tabsToUnload);
    // — the FFI seam (the await rides on the seam — the B366/B369
    // precedent; the original «TODO: unit test this» comment is
    // recorded, not mirrored).
    explicit_unload_tabs(&tabs);
}

/// Clean-room port: the OTHER-workspaces unloader
/// (`async unloadAllOtherWorkspaces()`,
/// `src/zen/spaces/ZenSpaceManager.mjs:1798-1810`, Q2716 — size
/// 14): the MIRROR !== leg (:1803 — null !== id is TRUE: a tab
/// WITHOUT the attribute PASSES the filter — faithful) + the SAME
/// 3 negative attributes (VERBATIM) -> the UNCONDITIONAL FFI call
/// (:1810 — NO early return: the empty list STILL calls the seam —
/// the W4 contrast) -> NO log leg. () return. The workspace_id
/// resolution + the caller-owned tab list — the unload_workspace
/// doc (same wiring). Probe b372_probe.js 16/16 (pins O1-O7,
/// X1-X2).
pub fn unload_all_other_workspaces(
    all_stored_tabs: &[u64],
    workspace_id: &str,
    get_attribute: impl Fn(u64, &str) -> Option<String>,
    has_attribute: impl Fn(u64, &str) -> bool,
    explicit_unload_tabs: impl FnOnce(&[u64]),
) {
    // JS :1801-1806 — the MIRROR filter (None != Some(id) — the
    // no-attribute tab passes; probe O1; the && chain
    // short-circuits — probe O6).
    let tabs: Vec<u64> = all_stored_tabs
        .iter()
        .copied()
        .filter(|tab| {
            get_attribute(*tab, "zen-workspace-id").as_deref() != Some(workspace_id)
                && !has_attribute(*tab, "zen-empty-tab")
                && !has_attribute(*tab, "zen-essential")
                && !has_attribute(*tab, "pending")
        })
        .collect();
    // JS :1810 — await gBrowser.explicitUnloadTabs(tabsToUnload);
    // — UNCONDITIONAL (the empty list still calls — probe O3; the
    // await rides on the seam — the B366/B369 precedent).
    explicit_unload_tabs(&tabs);
}

// --- B382: Q2778 isBookmarkInAnotherWorkspace (ZenSpaceManager.mjs:3451) ---

/// Clean-room port: the bookmark-workspace membership check
/// (`isBookmarkInAnotherWorkspace(bookmark)`,
/// `src/zen/spaces/ZenSpaceManager.mjs:3451-3474`, Q2778 — size 24;
/// POOL-FILTER RECONSIDERATION #2 batch — B382 step-0 triage of the
/// ZenSpaceManager size>20 tier (13 entries): clearAnyZombieTabs
/// (async + gBrowser FFI) and fixTabPositions (DOM _index/_pPos
/// mutation + gBrowser) REJECTED, this is the PURE logic body):
/// the falsy-guard fast path (:3452-3454 — `!this.
/// _workspaceBookmarksCache?.bookmarks` → false) is modelled by the
/// host passing an EMPTY entries slice — the guard path and the
/// empty-loop path both return false (observable equivalence; note
/// the private-window path sets `bookmarks: []` (:851) which is
/// TRUTHY in JS — an array is always truthy — so the guard does NOT
/// fire there, and the loop over [] returns false anyway). The loop
/// (:3460-3470) walks `Object.entries(cache.bookmarks)` — the cache
/// shape is a PLAIN object `{workspace_uuid: [guid strings]}`
/// (ZenSpaceBookmarksStorage.js:201-208 — GROUP_CONCAT split(",")):
/// a guid found in a list sets isInActiveWorkspace when the key
/// equals the active workspace (:3464-3465), isInOtherWorkspace
/// otherwise (:3467); the answer is `isInOther && !isInActive`
/// (:3473). NO SEAMS — all inputs host-extracted: bookmark.bookmark-
/// Guid (Option — undefined never matches a string guid), this.
/// activeWorkspace (Option — a nullish active makes EVERY match
/// count as "other": string key === nullish is FALSE, probe P8),
/// the entries slice. CALLERS: engine/browser/components/places/
/// content/browserPlacesViews.js:366/:1111 (gZenWorkspaces.
/// isBookmarkInAnotherWorkspace(child)). QUIRKS (recorded, NOT
/// fixed): (1) NO EARLY BREAK — the loop scans ALL entries (the
/// result depends only on the two flags; ORDER-INDEPENDENT — probe
/// P11; Object.entries key order reorders integer-like keys first,
/// but workspace UUIDs are non-integer → insertion order — moot for
/// the result); (2) the return is a boolean FLAG, not a count — a
/// guid duplicated inside one list still sets the flag once
/// (probe P9); (3) `bookmarkGuids.includes(bookmarkGuid)` is
/// SameValueZero on strings — None (undefined) NEVER matches a
/// string guid (probe P7); (4) strict `===` on the uuid comparison —
/// string vs nullish is FALSE (probe P8); (5) the leading-`#`
/// convention does NOT apply (public method — the B171 precedent);
/// (6) a method WITHOUT struct-state beyond the two host-extracted
/// reads → plain fn (the B360 convention). Probe b382_probe.js 12/12
/// ALL PASS (pins P1-P12).
#[must_use]
pub fn is_bookmark_in_another_workspace(
    bookmark_guid: Option<&str>,
    active_workspace_uuid: Option<&str>,
    entries: &[(String, Vec<String>)],
) -> bool {
    // JS :3457-3458 — let isInActiveWorkspace = false; let isInOtherWorkspace = false;
    let mut is_in_active = false;
    let mut is_in_other = false;
    // JS :3460-3462 — for (const [workspaceUuid, bookmarkGuids] of
    // Object.entries(this._workspaceBookmarksCache.bookmarks)) {
    for (workspace_uuid, bookmark_guids) in entries {
        // JS :3463 — if (bookmarkGuids.includes(bookmarkGuid)) {
        // — SameValueZero on strings; undefined never matches.
        let contains = bookmark_guids.iter().any(|guid| match bookmark_guid {
            Some(b) => guid == b,
            None => false,
        });
        if contains {
            // JS :3464 — if (workspaceUuid === activeWorkspaceUuid) {
            // — strict equality; a nullish active is never equal.
            let is_active = match active_workspace_uuid {
                Some(a) => workspace_uuid.as_str() == a,
                None => false,
            };
            if is_active {
                // JS :3465 — isInActiveWorkspace = true;
                is_in_active = true;
            } else {
                // JS :3467 — isInOtherWorkspace = true;
                is_in_other = true;
            }
        }
    }
    // JS :3472-3473 — Return true only if the bookmark is in another
    // workspace and not in the active one.
    is_in_other && !is_in_active
}

// --- B383: Q2699 saveWorkspace (ZenSpaceManager.mjs:1472) ---

/// Clean-room port: the workspace-cache save with insert-position
/// options (`saveWorkspace(workspaceData, {insertAfterId,
/// insertBeforeId})`, `src/zen/spaces/ZenSpaceManager.mjs:1472-1500`,
/// Q2699 — size 26; POOL-FILTER RECONSIDERATION #3 batch — B383
/// step-0 triage of the ZenSpaceManager size>20 tier: changeWorkspace
/// Q2726 (async + Promise.withResolvers state machine) and
/// changeWorkspaceFromCommandLine Q2725 (async + promiseInitialized +
/// state mutation) REJECTED): the falsy-guard fast path (:1476-1478 —
/// `privateWindowOrDisabled` -> return, NO propagate); the uuid
/// lookup (:1480-1482 — findIndex by `ws.uuid === workspaceData.uuid`);
/// the two insert-id lookups (:1483-1488 — EACH gated by the JS
/// FALSY test `insertBeforeId ? ... : -1` — "" is falsy -> absent);
/// the FOUR-branch priority (:1489-1497 — REPLACE-in-place FIRST,
/// then insert-BEFORE at the found index, then insert-AFTER at
/// after+1, then push); the propagate seam LAST (:1499 —
/// `#propagateWorkspaceData()`, called exactly once and only when the
/// guard passed). CARRIER (B380 precedent — the port takes its OWN
/// minimal carrier): `(uuid, entry)` GENERIC pairs — the entry is
/// OPAQUE to this function (only the uuid is read for identity; the
/// house has generic ports — Theme<T>, ChangeListener<T> — and the
/// (u64, Option) tuple-carrier precedent at :983). CALLER-OWNED
/// CACHE: the host passes its workspace list as `&mut` (the
/// change_listeners.rs:30 / gradient_generator.rs:132 / :983
/// precedent). QUIRKS (recorded, NOT fixed): (1) the falsy gate on
/// the insert ids — the port mirrors it with the empty-string filter
/// (None AND Some("") both model "absent" — probe P7); (2) REPLACE
/// beats the insert ids (:1489 — the index leg is the FIRST branch —
/// probe P6); (3) insert-BEFORE beats insert-AFTER when both are
/// found (:1491-1494 — the else-if order — probe P12); (4)
/// insert-after-the-LAST position appends (splice(len, 0, x) ==
/// push — probe P9); (5) the guard skips BOTH the mutation AND the
/// propagate (probe P1); (6) the leading-`#` of the seam is dropped
/// (the B171 precedent); (7) a method WITHOUT struct-state beyond
/// the host-extracted guard read -> plain fn (the B360 convention).
/// Probe b383_probe.js 12/12 ALL PASS (pins P1-P12).
pub fn save_workspace<T>(
    workspace_data: (String, T),
    insert_after_id: Option<&str>,
    insert_before_id: Option<&str>,
    private_window_or_disabled: bool,
    workspaces: &mut Vec<(String, T)>,
    propagate_workspace_data: impl FnOnce(),
) {
    // JS :1476-1478 — if (this.privateWindowOrDisabled) { return; }
    // — the GUARD-FIRST leg: NO mutation, NO propagate (probe P1).
    if private_window_or_disabled {
        return;
    }
    // JS :1479 — const workspacesData = this._workspaceCache; — the
    // caller-owned cache (the &mut parameter).
    // JS :1480-1482 — const index = workspacesData.findIndex(ws =>
    // ws.uuid === workspaceData.uuid);
    let index = workspaces
        .iter()
        .position(|(uuid, _)| uuid == &workspace_data.0);
    // JS :1483-1485 — const insertBeforeIndex = insertBeforeId
    // ? workspacesData.findIndex(...) : -1; — the FALSY gate:
    // None AND Some("") both model "absent" (probe P7).
    let insert_before_index = insert_before_id
        .filter(|id| !id.is_empty())
        .and_then(|id| workspaces.iter().position(|(uuid, _)| uuid == id));
    // JS :1486-1488 — the same falsy gate for insertAfterId.
    let insert_after_index = insert_after_id
        .filter(|id| !id.is_empty())
        .and_then(|id| workspaces.iter().position(|(uuid, _)| uuid == id));
    // JS :1489-1497 — the FOUR-branch priority: replace FIRST,
    // then insert-before, then insert-after, then push.
    if let Some(index) = index {
        // JS :1490 — workspacesData[index] = workspaceData;
        workspaces[index] = workspace_data;
    } else if let Some(before) = insert_before_index {
        // JS :1492 — workspacesData.splice(insertBeforeIndex, 0,
        // workspaceData);
        workspaces.insert(before, workspace_data);
    } else if let Some(after) = insert_after_index {
        // JS :1494 — workspacesData.splice(insertAfterIndex + 1, 0,
        // workspaceData); — after+1; the LAST position appends
        // (probe P9; the position is always < len — no overflow).
        workspaces.insert(after + 1, workspace_data);
    } else {
        // JS :1496 — workspacesData.push(workspaceData);
        workspaces.push(workspace_data);
    }
    // JS :1499 — this.#propagateWorkspaceData(); — LAST, exactly
    // once, only when the guard passed (probe P10).
    propagate_workspace_data();
}

/// Clean-room port: the workspace-cache reorder
/// (`reorderWorkspace(id, newPosition)`,
/// `src/zen/spaces/ZenSpaceManager.mjs:1633-1668`, Q2708 — size 36;
/// POOL-FILTER RECONSIDERATION #5 batch — B385 step-0 triage of the
/// ZenSpaceManager >=s36 remainder): find-by-uuid + bounds check +
/// splice-move + the order-changed guard for the cache-write and the
/// propagate. The body is SYNCHRONOUS (the async keyword WITHOUT an
/// await — a plain fn; the host wires the real promise if it needs
/// one). CARRIER (the save_workspace Q2699 B383 HOUSE precedent —
/// the same file, the same cache): (uuid, entry) GENERIC pairs, the
/// entry OPAQUE; the caller-owned cache rides as the `&mut`
/// parameter. The JS `getWorkspaces()` (:824-832) returns a COPY
/// (`[...this._workspaceCache]` — the splice mutates the copy and
/// :1665 REASSIGNS the cache) — the port mutates the caller-owned
/// cache IN PLACE (synchronous, no interleaving — the final content
/// is identical; the no-op path is net-zero). The ONE seam:
/// propagateWorkspaceData (the B383 seam shape — `impl FnOnce()`,
/// zero-arg; the closure captures the list). NAMING:
/// canonical_name("reorderWorkspace") = "reorder_workspace" (NO
/// leading underscore — the JS name is NOT a `_`-method; the
/// manager_getters house KEEPS the underscores for `_`-methods, but
/// this one has none). The library-sections seam parameter
/// `reorder_workspace` (on_pointer_up, name-only) is a DIFFERENT
/// namespace (the B383 lesson) — no collision. The i64 domain for
/// new_position: the observed callers pass INTEGER drop indices
/// (name-only: the library-section dropIndex / the ZenSpaceIcons
/// index — the space_creation.rs:92 precedent). QUIRKS (probe
/// b385_probe.js 12/12 — Node v24 host-language reimplementation):
/// (1) the GUARD-FIRST leg — the private flag returns with NO
/// mutation, NO propagate (probe P1); (2) find (:1639) + indexOf
/// (:1646) COLLAPSE into ONE first-match index — the object identity
/// is unrepresentable with the opaque entry, observationally
/// identical (probe P11 — the duplicate-uuid FIRST wins); (3) the
/// `currentIndex === -1` branch (:1647-1650) is DEAD defensive code
/// (find from the same array => indexOf >= 0) — RECORDED; (4) the
/// bounds check runs against the ORIGINAL length BEFORE the removal
/// (:1653) — newPosition == len-1 is VALID and appends at the END
/// (probe P5); (5) the order-changed guard (:1664): a no-op move
/// (cur == new) skips BOTH the cache write and the propagate — the
/// net-zero mutation is content-identical (probe P7/P9); (6) the
/// console.warn x3 branches (:1641/:1648/:1654) are DOCUMENTED, not
/// modelled (the tab_switch.rs:73-78 convention); (7) the propagate
/// fires EXACTLY ONCE, AFTER the mutation (probe P10/P12 — the
/// closure sees the already-mutated list); (8) a FRACTIONAL
/// newPosition: the JS splice truncates (ToIntegerOrInfinity) — the
/// i64 domain RECORDED the divergence, not modelled (the observed
/// callers pass integers).
pub fn reorder_workspace<T>(
    id: &str,
    new_position: i64,
    private_window_or_disabled: bool,
    workspaces: &mut Vec<(String, T)>,
    propagate_workspace_data: impl FnOnce(),
) {
    // JS :1634-1636 — if (this.privateWindowOrDisabled) { return; }
    // — the GUARD-FIRST leg: NO mutation, NO propagate (probe P1).
    if private_window_or_disabled {
        return;
    }
    // JS :1637 — const workspaces = this.getWorkspaces(); — a COPY
    //     of the cache (:831 — [...this._workspaceCache]); the port
    //     takes the caller-owned cache as `&mut` (the B383
    //     convention): the final content is identical (synchronous,
    //     no interleaving).
    // JS :1639 + :1646 — find-by-uuid + indexOf COLLAPSE into ONE
    //     first-match position (the object identity is
    //     unrepresentable with the opaque T — observationally
    //     identical; probe P11).
    let current_index = match workspaces.iter().position(|(uuid, _)| uuid == id) {
        Some(index) => index,
        // JS :1640-1643 — not-found: return (the console.warn
        //     :1641 — DOCUMENTED, not modelled — the
        //     tab_switch.rs:73-78 convention).
        None => return,
    };
    // JS :1647-1650 — the currentIndex === -1 branch: DEAD
    //     defensive code (find from the same array => indexOf >= 0)
    //     — RECORDED.
    // JS :1653-1658 — the bounds check against the ORIGINAL length
    //     (BEFORE the removal); the `||` short-circuit keeps the
    //     cast safe (the negative leg fires FIRST — probe P3).
    if new_position < 0 || new_position as usize >= workspaces.len() {
        // The console.warn :1654 — DOCUMENTED, not modelled.
        return;
    }
    // JS :1660 — workspaces.splice(currentIndex, 1); — the removal.
    let workspace = workspaces.remove(current_index);
    // JS :1661 — workspaces.splice(newPosition, 0, workspace); —
    //     the insertion into the SHRUNK list (newPosition == len-1
    //     APPENDS at the END — probe P5; the index is <= the
    //     post-removal len — no overflow).
    workspaces.insert(new_position as usize, workspace);
    // JS :1664-1667 — if (currentIndex !== newPosition) { ... } —
    //     the order-changed guard: a no-op move (cur == new) is
    //     net-zero (content-identical) and skips BOTH the cache
    //     write and the propagate (probe P7/P9).
    if current_index != new_position as usize {
        // JS :1665 — this._workspaceCache = workspaces; — the
        //     caller-owned `&mut` cache IS the cache (the in-place
        //     convention).
        // JS :1666 — this.#propagateWorkspaceData(workspaces); —
        //     LAST, EXACTLY ONCE (probe P10), the closure sees the
        //     ALREADY-mutated list (probe P12).
        propagate_workspace_data();
    }
}

/// Clean-room port: the addTab context-id resolver
/// (`getContextIdIfNeeded(userContextId, fromExternal,
/// triggeringPrincipal)`, `src/zen/spaces/ZenSpaceManager.mjs:3381-3425`,
/// Q2775 — size 45; POOL-FILTER RECONSIDERATION #6 batch — B386 step-0
/// triage of the ZenSpaceManager >=s36 remainder:
/// organizeTabsToWorkspaceSections Q2656 s43 REJECTED (the DOM
/// elements + the gBrowser.isTabGroup FFI + the tabs.splice
/// mutation)): PURE logic — the four gates, the unique-match filter
/// and the TRIPLE return. The real caller: the engine
/// Tabbrowser.sys.mjs:4065 (the destructure
/// `[userContextId, hasZenDefaultUserContextId, zenForcedWorkspaceId]`
/// — name-only; the browser tests pass `(undefined, false, null)` —
/// name-only). CARRIER (the is_bookmark_in_another_workspace Q2778
/// B382 HOUSE precedent — the same file): the read-only slice
/// `&[(uuid, container_tab_id)]` — the containerTabId domain: the
/// NUMBER with the `??= 0` default (:887). The ACTIVE-workspace
/// state rides as the host-extracted pair (active_workspace_uuid,
/// active_container_tab_id) — the B382 `Option<&str>` precedent +
/// the B308 host-state precedent (the JS
/// `getActiveWorkspaceFromCache()` lookup — `getWorkspaceFromId`
/// :798-805 — is host-side; the TWO body calls (:3408/:3414) are
/// the SAME synchronous lookup — the host extracts ONCE). FOLDS
/// (RECORDED): (1) the `triggeringPrincipal &&
/// .isAddonOrExpandedAddonPrincipal` gate folds into ONE bool (the
/// absent principal = false — observationally identical); (2) the
/// `this._workspaceCache` truthy gate (:3397) folds into the
/// empty-slice carrier (the null cache and the empty cache BOTH
/// fall through — zero matches); (3) the fromExternal BOOL-domain
/// fold: `!fromExternal` and `fromExternal !== true` are the SAME
/// on the bool domain (the wider-JS-
/// domain divergence RECORDED, not modelled — the observed callers
/// pass booleans); (4) the UNGUARDED `.uuid` at :3408 — the absent
/// active workspace throws TypeError in JS — the port models the
/// None leg as DIFFERENT (true -> force; the QUESTIONS B386
/// conservative continuation). NAMING:
/// canonical_name("getContextIdIfNeeded") = "get_context_id_if_needed"
/// (no leading underscore). The i64 domain for the ids (the
/// space_creation.rs:92 precedent — the observed callers pass
/// numbers). QUIRKS (probe b386_probe.js 12/12 — Node v24
/// host-language reimplementation): (1) G1 (the disabled gate)
/// returns the uc AS-PASSED (probe P1); (2) G2 (the addon gate)
/// returns the uc NULL-BY-GATE (probe P2) — the defined uc SKIPS it
/// (probe P3); (3) the force block needs should_force + the uc
/// DEFINED + !from_external (probes P8/P9 — the gates skip legs);
/// (4) the filter is the STRICT === on the container_tab_id; the
/// EXACTLY-ONE match count (:3406 — zero/two skip, probes P6/P7);
/// (5) the A1 comparison — the unique match vs the active uuid —
/// the EQUAL-active falls through (probe P5), the None-active folds
/// to DIFFERENT (probe P12 — the crash leg); (6) G3 — the strict
/// !== on the Option domain (the defined uc vs the nullish active
/// ctid is ALWAYS different — probe P10; the EQUAL skips to R1 —
/// probe P11); (7) R1 answers the ACTIVE uc (probe P3/P11); (8)
/// the pure-gate reorder (the cache truthy gate folds) is
/// observationally safe (no side effects in the gates).
#[allow(clippy::too_many_arguments)]
#[must_use]
pub fn get_context_id_if_needed(
    user_context_id: Option<i64>,
    from_external: bool,
    is_addon_or_expanded_addon_principal: bool,
    workspace_enabled: bool,
    should_force_container_tabs_to_workspace: bool,
    workspaces: &[(String, i64)],
    active_workspace_uuid: Option<&str>,
    active_container_tab_id: Option<i64>,
) -> (Option<i64>, bool, Option<String>) {
    // JS :3382-3384 — if (!this.workspaceEnabled) { return
    //     [userContextId, false, undefined]; } — the G1 gate: the
    //     uc AS-PASSED (probe P1).
    if !workspace_enabled {
        return (user_context_id, false, None);
    }
    // JS :3386-3392 — the G2 gate: the addon-principal FOLD + the
    //     uc-undefined typeof gate — the returned uc is NULL BY the
    //     gate (probe P2; the DEFINED uc skips it — probe P3).
    if is_addon_or_expanded_addon_principal && user_context_id.is_none() {
        return (user_context_id, false, None);
    }
    // JS :3394-3412 — the force block: shouldForceContainerTabsTo-
    //     Workspace && the uc DEFINED && the cache truthy (FOLDED —
    //     the empty slice and the null cache are the SAME) && !fromExternal (the
    //     PURE-gate reorder — observationally safe).
    if should_force_container_tabs_to_workspace && !from_external {
        // JS :3396 — typeof userContextId !== "undefined".
        if let Some(uc) = user_context_id {
            // JS :3401-3403 — the filter: the STRICT === on the
            //     container_tab_id (the defined number).
            let matching: Vec<&String> = workspaces
                .iter()
                .filter(|(_, container_tab_id)| *container_tab_id == uc)
                .map(|(uuid, _)| uuid)
                .collect();
            // JS :3406 — EXACTLY one match (zero/two skip — probes
            //     P6/P7).
            if matching.len() == 1 {
                // JS :3408 — workspace.uuid !== this
                //     .getActiveWorkspaceFromCache().uuid — the
                //     UNGUARDED .uuid: the None leg folds to
                //     DIFFERENT (true — the QUESTIONS B386
                //     conservative leg; probe P12); the EQUAL-active
                //     falls through (probe P5).
                if active_workspace_uuid != Some(matching[0].as_str()) {
                    // JS :3409 — return [userContextId, true,
                    //     workspace.uuid].
                    return (Some(uc), true, Some(matching[0].clone()));
                }
            }
        }
    }
    // JS :3414-3415 — const activeWorkspace = this
    //     .getActiveWorkspaceFromCache(); const
    //     activeWorkspaceUserContextId = activeWorkspace
    //     ?.containerTabId; — the HOST-EXTRACTED active uc (the
    //     ?. chain folds into the Option).
    let active_uc = active_container_tab_id;
    // JS :3417-3423 — if (fromExternal !== true && typeof
    //     userContextId !== "undefined" && userContextId
    //     !== activeWorkspaceUserContextId) { return [userContextId,
    //     false, undefined]; } — the G3 gate: the BOOL-domain fold
    //     (!from_external and !== true are the SAME on the bool
    //     domain); the strict !== on the Option
    //     domain (the defined uc vs the nullish active is ALWAYS
    //     different — probe P10; the EQUAL skips — probe P11).
    if !from_external {
        if let Some(uc) = user_context_id {
            if Some(uc) != active_uc {
                // JS :3422 — [userContextId, false, undefined].
                return (Some(uc), false, None);
            }
        }
    }
    // JS :3424 — return [activeWorkspaceUserContextId, true,
    //     undefined]; — R1 answers the ACTIVE uc (probe P3/P11).
    (active_uc, true, None)
}

/// Clean-room port: the tab-visibility predicate
/// (`_shouldShowTab(tab, workspaceUuid, containerId, workspaces)`,
/// `src/zen/spaces/ZenSpaceManager.mjs:2628-2674`, Q2747 — size 47;
/// POOL-FILTER RECONSIDERATION #7 batch — B387 step-0: the
/// ZenSpaceManager >=s36 remainder — the smallest non-STUCK
/// unverified after B385/B386 closed reorderWorkspace/getContextId-
/// IfNeeded). The three callers (name-only):
/// #shouldShowTabInCurrentWorkspace (:2599 — the NUMBER containerId
/// leg — the containerTabId ??= 0), _handleTabSelection (:2694 —
/// :2681 containerTabId?.toString() — the STRING leg) and
/// getTabsToExclude (:3432 — :3429 getAttribute("usercontextid")
/// ?? "0" — the STRING leg). The tab DOM reads (getAttribute x3 +
/// hasAttribute + closing) ride as HOST-EXTRACTED values; the ONE
/// seam: moveTabToWorkspace — the DATA-FIRST shape (the u64 tab
/// handle + the workspace uuid — the move_tab_to_workspace port
/// domain, name-only; the seam parameter does NOT collide with the
/// free fn — the B383/B385 lesson). CARRIER: the minimal
/// observable-reads slice `&[container_tab_id]` (the some()-filter
/// reads ONLY containerTabId — the uuid is NOT read here; the B382
/// slice-carrier philosophy). DOMAIN (RECORDED — QUESTIONS B387):
/// containerId is MIXED across the callers — the NUMBER leg (the
/// containerTabId ??= 0 — 0 FALSY -> the else leg) vs the STRING
/// leg (the "0" TRUTHY -> the == branch); the STRING leg DOMINATES
/// (2/3) — the port models `Option<&str>` (the falsy gate: None AND
/// Some("") — the B383 precedent); the NUMBER-leg divergence
/// RECORDED, not modelled. The LOOSE == (tabContextId ==
/// containerId): between TWO strings it IS === (the strict string
/// compare) — the coercion domain (string vs number) outside the
/// modelled domain. The parseInt: the LENIENT JS parse vs the
/// STRICT Rust parse — the divergence RECORDED (the realistic
/// usercontextid domain: the numeric strings); the NaN leg:
/// parseInt("abc") = NaN — NaN === x is FALSE — !some -> TRUE
/// (modelled via the parse Err leg). NAMING: the leading underscore
/// KEPT (the manager_getters house — the _should_change_to_tab
/// precedent; canonical_name strips it for the audit BOTH sides —
/// compatible). QUIRKS (probe b387_probe.js 12/12 — Node v24
/// host-language reimplementation): (1) the GLANCE gate is FIRST
/// (always true — even while closing — probe P1); (2) the CLOSING
/// gate never shows (issue #10666 — probe P2); (3) the essential +
/// !containerSpecificEssentials leg shows ALL (probe P3); (4) the
/// containerId TRUTHY gate + the == match/mismatch (probes P4/P5);
/// (5) the no-container leg: the "" and "0" short-circuits (probes
/// P6/P7) + the some()/!some container membership (probes P8/P9);
/// (6) the NON-NUMERIC ctx -> the Err/NaN leg -> true (probe P10);
/// (7) the non-essential falsy tab-workspace-id gate fires the seam
/// (tab, uuid) + true (probe P11 — the Some("") leg; the null leg
/// structurally identical); (8) the strict string compare mismatch
/// -> false + NO seam (probe P12); (9) the ?? "0" default applies
/// to the RAW attribute (the "" empty attribute does NOT trigger
/// it — probe P7).
#[allow(clippy::too_many_arguments)]
#[must_use]
pub fn _should_show_tab(
    tab: u64,
    workspace_uuid: &str,
    container_id: Option<&str>,
    is_essential: bool,
    tab_workspace_id: Option<&str>,
    tab_context_id: Option<&str>,
    is_glance_tab: bool,
    is_closing: bool,
    container_specific_essentials: bool,
    container_tab_ids: &[i64],
    move_tab_to_workspace: impl FnOnce(u64, &str),
) -> bool {
    // JS :2629 — const isEssential = tab.getAttribute("zen-essential")
    //     === "true"; — the HOST-EXTRACTED bool (the === "true"
    //     comparison rides host-side).
    // JS :2630 — const tabWorkspaceId = tab.getAttribute
    //     ("zen-workspace-id"); — Option<&str> (null = absent).
    // JS :2631 — const tabContextId = tab.getAttribute("usercontextid")
    //     ?? "0"; — the DEFAULT applies INSIDE the port (the raw
    //     attribute Option; the "" empty attribute does NOT trigger
    //     the ?? — probe P7).
    let tab_context_id = tab_context_id.unwrap_or("0");
    // JS :2633-2635 — if (tab.hasAttribute("zen-glance-tab")) {
    //     return true; } — the GLANCE gate FIRST (always show —
    //     even while closing; probe P1).
    if is_glance_tab {
        return true;
    }
    // JS :2640-2642 — if (tab.closing) { return false; } — the
    //     CLOSING gate: never show (issue #10666 — probe P2).
    if is_closing {
        return false;
    }
    // JS :2645-2663 — the essential leg.
    if is_essential {
        // JS :2646-2648 — if (!this.containerSpecificEssentials) {
        //     return true; } — show ALL essentials (probe P3).
        if !container_specific_essentials {
            return true;
        }
        // JS :2650-2653 — if (containerId) { return tabContextId
        //     == containerId; } — the TRUTHY gate (None AND
        //     Some("") falsy — the B383 precedent); the LOOSE ==
        //     between TWO strings IS === (probes P4/P5).
        if let Some(cid) = container_id.filter(|c| !c.is_empty()) {
            return tab_context_id == cid;
        }
        // JS :2656-2662 — return (!tabContextId ||
        //     tabContextId === "0" || !workspaces.some(w =>
        //     w.containerTabId === parseInt(tabContextId, 10)));
        // — the "" and "0" short-circuits (probes P6/P7).
        if tab_context_id.is_empty() || tab_context_id == "0" {
            return true;
        }
        // The STRICT parse (the Rust mirror of the parseInt — the
        // lenient-JS divergence RECORDED); the Err/NaN leg: the
        // NaN === x is FALSE -> !some -> TRUE (probe P10); the
        // membership: some()/!some (probes P8/P9).
        match tab_context_id.parse::<i64>() {
            Ok(ctid) => !container_tab_ids.contains(&ctid),
            Err(_) => true,
        }
    } else {
        // JS :2666-2670 — if (!tabWorkspaceId) { this
        //     .moveTabToWorkspace(tab, workspaceUuid); return true;
        // } — the FALSY gate (None AND Some("") absent — the B383
        // precedent); the DATA-FIRST seam (the u64 tab handle +
        // the uuid — probe P11; the seam parameter does NOT
        // collide with the free fn — the B383/B385 lesson).
        let Some(ws_id) = tab_workspace_id.filter(|w| !w.is_empty()) else {
            move_tab_to_workspace(tab, workspace_uuid);
            return true;
        };
        // JS :2673 — return tabWorkspaceId === workspaceUuid; —
        //     the STRICT string compare (probe P12 — the mismatch
        //     false + NO seam).
        ws_id == workspace_uuid
    }
}

// --- B403: ZenSpaceManager medium cluster — BATCH of 6 (the B401/B402
//     precedent): Q2638 initializeEmptyTab + Q2662 sessionRestoreContainer +
//     Q2683 initializeWorkspaceBookmarks + Q2704 getWorkspaceIcon +
//     Q2710 unpinnedTabsInWorkspace + Q2721 prepareNewWorkspace.
//     House = manager_getters.rs (the B385/B386/B387 extension precedent).
//     Probe b403_probe.js 89/89 ALL PASS (pins I1-I7, II1-II9, III1-III8,
//     IV1-IV12, V1-V9, VI1-VI10).

/// Carrier of one `gBrowser.tabs` candidate for the empty-tab scan
/// (`ZenSpaceManager.mjs:277-283`). HOST-extracted facts: the
/// `hasAttribute("zen-empty-tab")` presence (the attribute name is
/// VERBATIM — the DOM read rides host-side) and `pinned`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EmptyTabCandidate {
    pub id: u64,
    pub has_zen_empty_tab: bool,
    pub pinned: bool,
}

/// The `addTrustedTab` options object (`:286-293`) — ALL six members
/// VERBATIM; the port BUILDS the object and the seam receives it (the
/// B115/B118 literal precedent).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EmptyTabOptions {
    pub in_background: bool,
    pub user_context_id: i64,
    pub for_zen_empty_tab: bool,
    pub skip_animation: bool,
    pub skip_background_notify: bool,
    pub bulk_ordered_open: bool,
}

/// Clean-room port: the empty-tab initializer (`#initializeEmptyTab()`,
/// `src/zen/spaces/ZenSpaceManager.mjs:276-293`, Q2638 — size 18): the
/// SCAN for an existing session-store empty tab (the
/// `hasAttribute("zen-empty-tab") && !pinned` gate — the && SHORT-CIRCUIT:
/// a tab WITHOUT the attribute is NEVER consulted for pinned, probe I6) +
/// the VERBATIM log `"Found existing empty tab from session store!"`
/// (:280) + the FIRST match WINS (the loop RETURNS at the match — the
/// tabs after it are NOT visited, probe I7b) + the CREATION fallback
/// `gBrowser.addTrustedTab("about:blank", {...})` (:285-293 — the url
/// and the six options VERBATIM). The outcome is the CHOSEN tab
/// identity — the found tab's id OR the addTrustedTab result (BOTH legs
/// assign `this._emptyTab`, :282/:285 — the assignment itself is
/// host-side; the port returns the identity — the B386 data-first
/// convention). The `#`-private convention is DROPPED (B171). QUIRKS
/// (recorded, NOT fixed): (1) the scan is over the SNAPSHOT slice — the
/// live `gBrowser.tabs` collection is host-side (the B387 minimal-reads
/// precedent); (2) `hasAttribute` PRESENCE vs value — any value
/// (including "") passes (probe I1a); (3) the creation path does NOT
/// log (probe I3b). Probe b403_probe.js pins I1-I7.
#[must_use]
pub fn initialize_empty_tab(
    tabs: &[EmptyTabCandidate],
    log: impl FnOnce(&str),
    add_trusted_tab: impl FnOnce(&str, EmptyTabOptions) -> u64,
) -> u64 {
    // JS :277-283 — for (const tab of gBrowser.tabs) { if (tab.
    //     hasAttribute("zen-empty-tab") && !tab.pinned) { ... return; } }
    for tab in tabs {
        // JS :279 — the && SHORT-CIRCUIT: pinned is read ONLY when the
        // attribute is present (probe I6).
        if tab.has_zen_empty_tab && !tab.pinned {
            // JS :280 — the VERBATIM log message.
            log("Found existing empty tab from session store!");
            // JS :281-282 — this._emptyTab = tab; return; — the identity
            // of the FOUND tab (the assignment rides host-side).
            return tab.id;
        }
    }
    // JS :285-293 — this._emptyTab = gBrowser.addTrustedTab("about:blank",
    //     { ...six VERBATIM options }); — the creation fallback.
    add_trusted_tab(
        "about:blank",
        EmptyTabOptions {
            in_background: true,
            user_context_id: 0,
            for_zen_empty_tab: true,
            skip_animation: true,
            skip_background_notify: true,
            bulk_ordered_open: true,
        },
    )
}

/// Carrier of one session-store tab-data record (the `ZenSpaceManager.
/// mjs:560-564` JSDoc — "Session store data of the tab"): the four
/// observed members. HOST-extracted: `zen_essential` truthiness (any
/// truthy value) and `pinned` truthiness; `user_context_id` and
/// `zen_workspace` stay RAW (Option — the undefined legs pass through
/// to the delegates unchanged).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionTabData {
    pub zen_essential: bool,
    pub user_context_id: Option<i64>,
    pub zen_workspace: Option<String>,
    pub pinned: bool,
}

/// The container pair of one workspace element — the `.pinnedTabsContainer`
/// / `.tabsContainer` property reads (`:604-610`). Option models the
/// falsy legs (undefined/null — the JS `!spaceElement?.tabsContainer`
/// falsy check; the host maps falsy to None — a DOM element id is never
/// 0).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpaceContainers {
    pub pinned_tabs_container: Option<u64>,
    pub tabs_container: Option<u64>,
}

/// Clean-room port: the session-restore container resolver
/// (`#sessionRestoreContainer(aTabData)`,
/// `src/zen/spaces/ZenSpaceManager.mjs:598-611`, Q2662 — size 14): the
/// ESSENTIAL gate FIRST (:599-601 — `aTabData.zenEssential` →
/// `getEssentialsSection(aTabData.userContextId)`, the userContextId
/// passed AS-IS — the parseInt-||-0 quirk inside the Q2649 NS delegate
/// is host-side; probe II1b); the element lookup
/// `workspaceElement(aTabData.zenWorkspace)` (:602 — the undefined
/// workspace passes through, probe II8b); the FALLBACK gate (:603-606 —
/// `!spaceElement?.tabsContainer`: the element MISSING **or** the
/// tabsContainer FALSY both fall back to `activeWorkspaceElement`);
/// the PINNED ternary (:608-610 — pinned → pinnedTabsContainer, else
/// tabsContainer). The `#`-private convention is DROPPED (B171). QUIRKS
/// (recorded, NOT fixed): (1) the fallback condition checks ONLY
/// tabsContainer — a truthy tabsContainer + pinned with a FALSY
/// pinnedTabsContainer passes undefined through with NO re-check and NO
/// fallback (probe II6); (2) a NULL active fallback element makes the
/// JS throw a TypeError on the property read — the port is TOTAL (None,
/// no panic — probe II9); (3) the getEssentialsSection delegate CREATES
/// a fallback hbox when the section is missing (:392-395 — host-side;
/// the seam's Option models the total contract). Probe b403_probe.js
/// pins II1-II9.
#[must_use]
pub fn session_restore_container(
    tab_data: &SessionTabData,
    get_essentials_section: impl FnOnce(Option<i64>) -> Option<u64>,
    workspace_containers: impl FnOnce(Option<&str>) -> Option<SpaceContainers>,
    active_containers: impl FnOnce() -> Option<SpaceContainers>,
) -> Option<u64> {
    // JS :599-601 — if (aTabData.zenEssential) { return this.
    //     getEssentialsSection(aTabData.userContextId); } — the
    //     ESSENTIAL gate FIRST (short-circuits the whole element path,
    //     probe II1c).
    if tab_data.zen_essential {
        return get_essentials_section(tab_data.user_context_id);
    }
    // JS :602-606 — let spaceElement = this.workspaceElement(aTabData.
    //     zenWorkspace); if (!spaceElement?.tabsContainer) { spaceElement =
    //     this.activeWorkspaceElement; } — the MISSING-or-FALSY fallback.
    let containers = match workspace_containers(tab_data.zen_workspace.as_deref()) {
        Some(c) if c.tabs_container.is_some() => Some(c),
        _ => active_containers(),
    };
    // JS :608-610 — return aTabData.pinned ? spaceElement.pinnedTabsContainer
    //     : spaceElement.tabsContainer;
    let Some(c) = containers else {
        // QUIRK (probe II9): a null active element THROWS in the JS
        // (TypeError on the property read) — the port returns None
        // (TOTAL, no panic — the lib prohibition).
        return None;
    };
    if tab_data.pinned {
        c.pinned_tabs_container
    } else {
        c.tabs_container
    }
}

/// The bookmarks-cache record — the `{ bookmarks, lastChangeTimestamp }`
/// object (`:850-853`/:866). The `bookmarks` field is the B382 HOUSE
/// convention: the entries pairs `Vec<(uuid, guids)>` (the plain-object
/// shape `{workspace_uuid: [guid strings]}` — ZenSpaceBookmarksStorage.
/// js:201-208 GROUP_CONCAT split(","); the is_bookmark_in_another_
/// workspace Q2778 precedent). QUIRK: the private-window path writes an
/// empty ARRAY `[]` (:851) while the fetch path writes the OBJECT map —
/// the two JS shapes collapse into the empty-vs-filled slice (an empty
/// slice iterates identically — the B382 guard analysis).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkspaceBookmarksCache {
    pub bookmarks: Vec<(String, Vec<String>)>,
    pub last_change_timestamp: i64,
}

/// The three legs of the bookmarks-cache initializer — the cache-write
/// the port models (the JS function returns undefined on ALL legs; the
/// outcome carries WHAT was written — the testable side effect).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BookmarksInitOutcome {
    /// privateWindowOrDisabled — cache := { bookmarks: [],
    /// lastChangeTimestamp: 0 } (:850-854 — the ARRAY shape, the B382
    /// quirk note).
    PrivateWindowEmpty,
    /// The cache is ALREADY present — no write (:856-859; the cache
    /// object is ALWAYS truthy — probe III6).
    AlreadyCached,
    /// Fetched — cache := { bookmarks, lastChangeTimestamp } (:861-866).
    Fetched(WorkspaceBookmarksCache),
}

/// Clean-room port: the bookmarks-cache initializer
/// (`async #initializeWorkspaceBookmarks()`,
/// `src/zen/spaces/ZenSpaceManager.mjs:848-867`, Q2683 — size 20): the
/// GATE ORDER — privateWindowOrDisabled FIRST (:849, probe III7a — it
/// wins even when a cache is present, III7), then the cache-presence
/// check (:856); the fetch `Promise.all([getBookmarkGuidsByWorkspace(),
/// getLastChangeTimestamp()])` (:861-864) — BOTH seams are started
/// BEFORE the await resolves, in ARGUMENT order (guids FIRST, ts
/// SECOND — probe III4a/b; the async/await models as the sequential
/// chain — the observer_function Q2633 precedent: the seams are
/// synchronous, the host owns the await; the Rust struct fields
/// evaluate in written order — guids FIRST). The DONE
/// private_window_or_disabled getter (Q2671) is a HOST-side VALUE
/// (the B386 host-extract convention). The `#`-private convention is
/// DROPPED (B171). QUIRKS (recorded, NOT fixed): (1) the [] vs {}
/// bookmarks shape (the carrier doc — the B382 collapse); (2) the
/// entries slice preserves the seam's ORDER (no sorting quirk — the
/// GROUP BY result order is host-side); (3) the timestamp is a raw
/// passthrough — the parseInt-||-0 in getLastChangeTimestamp is
/// host-side (probe III8: 0 stays 0); (4) the cache-presence leg does
/// NOT touch the seams (probe III2b). Probe b403_probe.js pins
/// III1-III8.
#[must_use]
pub fn initialize_workspace_bookmarks(
    private_window_or_disabled: bool,
    cached: bool,
    get_bookmark_guids: impl FnOnce() -> Vec<(String, Vec<String>)>,
    get_last_change_timestamp: impl FnOnce() -> i64,
) -> BookmarksInitOutcome {
    // JS :849-854 — if (this.privateWindowOrDisabled) { this.
    //     _workspaceBookmarksCache = { bookmarks: [], lastChangeTimestamp: 0 };
    //     return; } — the FIRST gate.
    if private_window_or_disabled {
        return BookmarksInitOutcome::PrivateWindowEmpty;
    }
    // JS :856-859 — if (this._workspaceBookmarksCache) { return; } —
    //     the presence check (the cache object is always truthy).
    if cached {
        return BookmarksInitOutcome::AlreadyCached;
    }
    // JS :861-866 — const [bookmarks, lastChangeTimestamp] = await
    //     Promise.all([...]); this._workspaceBookmarksCache = {...};
    //     — the fetch; the fields evaluate in written order (guids
    //     FIRST — the Promise.all argument order, probe III4a).
    BookmarksInitOutcome::Fetched(WorkspaceBookmarksCache {
        bookmarks: get_bookmark_guids(),
        last_change_timestamp: get_last_change_timestamp(),
    })
}

/// Carrier of one workspace record for the icon getter — the two
/// observed members (`:1535-1547`). HOST-extracted; `icon` stays RAW
/// (the "" vs undefined legs differ — the DONE workspace_has_icon Q2703
/// gate `icon && icon !== ""`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkspaceIconInput {
    pub icon: Option<String>,
    pub name: String,
}

/// Clean-room port: the workspace-icon getter (`getWorkspaceIcon(workspace)`,
/// `src/zen/spaces/ZenSpaceManager.mjs:1535-1547`, Q2704 — size 13): the
/// DONE workspace_has_icon gate FIRST (:1536-1538 — the DIRECT call,
/// same module; icon "0" is TRUTHY in JS → passthrough, probe IV9 — the
/// gate models `icon && icon !== ""` only); the TRY leg (:1539-1543 —
/// `lazy.graphemes.segment(name).containing().segment.toUpperCase()` —
/// the FIRST GRAPHEME uppercased; the Intl.Segmenter `containing()`
/// API returns the segment at index 0; the segmentation rides the
/// HOST — the B356 shorten_space_name precedent; None = the leg THREW);
/// the CATCH leg (:1544-1546 — `Array.from(name)[0]?.toUpperCase()` —
/// the first CODE POINT, optional-chained: an empty name yields
/// undefined). QUIRKS (recorded, NOT fixed): (1) GRAPHEME vs CODE-POINT
/// divergence — a decomposed e + U+0301 name: the try leg returns the
/// whole grapheme uppercased (E + U+0301 — the combining char passes
/// toUpperCase), the catch leg ONE code point (E — probe IV4b);
/// (2) the Rust `char::to_uppercase` was VERIFIED equivalent to the JS
/// `String.prototype.toUpperCase` on the witness set (the Math-Alpha
/// IDENTITY set U+1D44E/U+1D465 — both engines identity, probe IV12;
/// sharp-s U+00DF → SS multi-char; Greek U+03C9 → U+03A9, probe IV11;
/// Deseret U+10428 → U+10400, probe IV8 — rustc cross-check, no
/// divergence); (3) the empty name
/// yields undefined on BOTH legs (probe IV6/IV6b); (4) the
/// `lazy.graphemes` lazy getter (:24 — `new Intl.Segmenter()`,
/// granularity default grapheme) is host-side. The public `get`
/// convention is KEPT (the B171 precedent covers the `#`-drop only —
/// this is a public method). Probe b403_probe.js pins IV1-IV12.
#[must_use]
pub fn get_workspace_icon(
    workspace: &WorkspaceIconInput,
    grapheme_segment_upper: impl FnOnce(&str) -> Option<String>,
) -> Option<String> {
    // JS :1536-1538 — if (this.workspaceHasIcon(workspace)) { return
    //     workspace.icon; } — the DONE Q2703 gate (direct call — the
    //     icon field is what the gate reads).
    if workspace_has_icon(workspace.icon.as_deref()) {
        return workspace.icon.clone();
    }
    // JS :1539-1543 — try { return lazy.graphemes.segment(workspace.name)
    //     .containing().segment.toUpperCase(); } — the FIRST-GRAPHEME
    //     leg; the seam returns None when the leg throws.
    if let Some(segment) = grapheme_segment_upper(&workspace.name) {
        return Some(segment);
    }
    // JS :1544-1546 — catch { return Array.from(workspace.name)[0]
    //     ?.toUpperCase(); } — the FIRST-CODE-POINT leg; Array.from
    //     iterates CODE POINTS (Rust chars()), the ?. yields None on
    //     the empty name.
    workspace
        .name
        .chars()
        .next()
        .map(|ch| ch.to_uppercase().collect::<String>())
}

/// Carrier of one stored-tab fact for the unpinned filter
/// (`ZenSpaceManager.mjs:1716-1719` — the filter predicate reads).
/// HOST-extracted: `zen_workspace_id` = the `getAttribute("zen-workspace-id")`
/// value (None = absent — the attribute name is VERBATIM, the DOM read
/// rides host-side), `visible`, `pinned`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkspaceTabFacts {
    pub id: u64,
    pub zen_workspace_id: Option<String>,
    pub visible: bool,
    pub pinned: bool,
}

/// Clean-room port: the unpinned-tabs filter (`#unpinnedTabsInWorkspace(workspaceID)`,
/// `src/zen/spaces/ZenSpaceManager.mjs:1706-1720`, Q2710 — size 15): the
/// SOURCE selection — the workspace element present → `#tabsInContainers
/// ([pinnedTabsContainer, tabsContainer])` (the Q2780 NS delegate seam
/// — the array ORDER: PINNED FIRST, probe V1a; element null → the
/// `allStoredTabs` getter — the Q2779 NS seam) + the THREE-predicate
/// filter (:1715-1719 — the STRICT `===` on the attribute value vs
/// workspaceID: null NEVER matches, probe V6; `visible` must be true;
/// `!pinned`). The result is the tab IDENTITIES (Vec<u64>) — the B387
/// data-first convention; Array.filter preserves the source ORDER. The
/// `#`-private convention is DROPPED (B171). QUIRKS (recorded, NOT
/// fixed): (1) the falsy-container legs — a None container slot passes
/// into the Q2780 seam as-is (the JS `container.children` on undefined
/// THROWS — the host must supply real containers; the port forwards);
/// (2) the strict-equality "" edge — workspaceID "" matches a tab whose
/// attribute value is "" (probe V9 — no special-casing); (3) the
/// allStoredTabs leg fires ONLY when the element is null (probe V2b —
/// the Q2780 seam is NOT called then). Probe b403_probe.js pins V1-V9.
#[must_use]
pub fn unpinned_tabs_in_workspace(
    workspace_id: &str,
    workspace_containers: impl FnOnce(&str) -> Option<SpaceContainers>,
    tabs_in_containers: impl FnOnce(&[Option<u64>]) -> Vec<WorkspaceTabFacts>,
    all_stored_tabs: impl FnOnce() -> Vec<WorkspaceTabFacts>,
) -> Vec<u64> {
    // JS :1707-1714 — const workspaceElement = this.workspaceElement
    //     (workspaceID); const tabs = workspaceElement ? this.
    //     #tabsInContainers([workspaceElement.pinnedTabsContainer,
    //     workspaceElement.tabsContainer]) : this.allStoredTabs;
    let tabs = match workspace_containers(workspace_id) {
        Some(c) => tabs_in_containers(&[c.pinned_tabs_container, c.tabs_container]),
        None => all_stored_tabs(),
    };
    // JS :1715-1719 — return tabs.filter(tab => tab.getAttribute
    //     ("zen-workspace-id") === workspaceID && tab.visible && !tab.pinned);
    tabs.into_iter()
        .filter(|tab| {
            tab.zen_workspace_id.as_deref() == Some(workspace_id) && tab.visible && !tab.pinned
        })
        .map(|tab| tab.id)
        .collect()
}

/// Carrier of one `gBrowser.tabs` candidate for the new-workspace move
/// (`ZenSpaceManager.mjs:1915-1922`). HOST-extracted facts:
/// `has_workspace_id` = the `hasAttribute("zen-workspace-id")` presence
/// (the attribute name VERBATIM — the DOM read rides host-side),
/// `pinned`, `zen_essential` = the `getAttribute("zen-essential") ===
/// "true"` STRING comparison (the host extracts the bool — the B382
/// host-extract convention; an absent attribute is null, and null ===
/// "true" is FALSE, probe VI9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TabMoveCandidate {
    pub id: u64,
    pub has_workspace_id: bool,
    pub pinned: bool,
    pub zen_essential: bool,
}

/// Clean-room port: the new-workspace tab mover (`#prepareNewWorkspace(space)`,
/// `src/zen/spaces/ZenSpaceManager.mjs:1914-1930`, Q2721 — size 17): the
/// SCAN over `gBrowser.tabs` — the THREE-predicate gate (:1918-1922 —
/// `!tab.hasAttribute("zen-workspace-id") && !tab.pinned && !isEssential`
/// — the && chain; the essential leg is the `getAttribute("zen-essential")
/// === "true"` STRING comparison, host-extracted); each qualifier is
/// MOVED via `this.moveTabToWorkspace(tab, space.uuid)` (the uuid
/// VERBATIM — probe VI8) and COUNTED; the `tabCount === 0` leg
/// (:1925-1928 — EXACTLY zero, NOT <=) calls `this.selectEmptyTab()`
/// (the Q2637 NS delegate — the default argument newTabTarget=null is
/// host-side). NO RETURN — the JS statement (the B360/D2 convention;
/// the tabCount is host-observable through the move seam). The
/// `#`-private convention is DROPPED (B171). QUIRKS (recorded, NOT
/// fixed): (1) the move seam is FnMut — the JS calls the delegate PER
/// qualifying tab inside the loop (the _should_show_tab Q2747 B387 seam
/// precedent — that call site fires at most ONCE, hence FnOnce there);
/// (2) the snapshot slice — the live collection is host-side;
/// (3) selectEmptyTab fires EXACTLY at tabCount === 0 (probe VI7/VI10 —
/// not per-tab, not <= 0); (4) the essential leg compares the STRING
/// "true" — "false"/any other value is NOT essential (probe VI3).
/// Probe b403_probe.js pins VI1-VI10.
pub fn prepare_new_workspace(
    space_uuid: &str,
    tabs: &[TabMoveCandidate],
    mut move_tab_to_workspace: impl FnMut(u64, &str),
    select_empty_tab: impl FnOnce(),
) {
    // JS :1915-1924 — let tabCount = 0; for (let tab of gBrowser.tabs)
    //     { const isEssential = tab.getAttribute("zen-essential") === "true";
    //     if (!tab.hasAttribute("zen-workspace-id") && !tab.pinned &&
    //     !isEssential) { this.moveTabToWorkspace(tab, space.uuid);
    //     tabCount++; } }
    let mut tab_count = 0usize;
    for tab in tabs {
        // JS :1918-1922 — the && chain; the essential leg is the
        // === "true" STRING comparison (host-extracted bool).
        if !tab.has_workspace_id && !tab.pinned && !tab.zen_essential {
            // JS :1920 — this.moveTabToWorkspace(tab, space.uuid);
            move_tab_to_workspace(tab.id, space_uuid);
            // JS :1921 — tabCount++;
            tab_count += 1;
        }
    }
    // JS :1925-1928 — if (tabCount === 0) { this.selectEmptyTab(); }
    if tab_count == 0 {
        select_empty_tab();
    }
}

/// Clean-room carrier: the workspace-change options object
/// (`{ onInit, alwaysChange, whileScrolling }` — the
/// `#performWorkspaceChange` destructuring at
/// `ZenSpaceManager.mjs:2019-2021`; every observed tail element is
/// ONE such object — :962 `{ onInit: true }`, :1978
/// `{ alwaysChange: true }`, the rest pass NO tail — the VARIADIC
/// `...args` models as a slice; the JS destructures ONLY the first
/// element (the extra elements are ignored — QUIRK recorded, the
/// B404 probe CW6). The B403 `EmptyTabOptions` precedent: the port
/// BUILDS the object and the seam receives it (the B115/B118
/// literal precedent). NAMING DIVERGENCE from the Q2724 tail
/// convention (`&[u64]` opaque handles): Q2726's call sites :962
/// and :1978 PASS real options objects — the structured carrier
/// wins for faithfulness (Q2725 builds `{ alwaysChange: true }`
/// VERBATIM); the host adapts the Q2724 seam at integration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkspaceChangeOptions {
    pub on_init: bool,
    pub always_change: bool,
    pub while_scrolling: bool,
}

/// Clean-room port: the workspace switcher (`changeWorkspace(workspace,
/// ...args)`, `src/zen/spaces/ZenSpaceManager.mjs:1984-2006`, Q2726 —
/// size 23): the `workspaceEnabled` gate returns the input UNCHANGED
/// (probe CW1 — zero side effects); the enabled leg: `finishSwitchAnimations()`
/// (the Q2727 DONE port — the DIRECT call; the context animation list is
/// a host-side snapshot — the port doc at :896 names this port the
/// consumer), `await this.#currentSpaceSwitchContext.promise` +
/// `Promise.withResolvers` + the context reset (HOST-SIDE — the
/// sequential-chain convention, the `observer_function` Q2633 precedent),
/// `#inChangingWorkspace = true`, the try-leg (`log` + the awaited
/// `#performWorkspaceChange` + `updateWorkspacesChangeContextMenu`), the
/// catch-leg (`console.error("gZenWorkspaces: Error changing workspace",
/// e)` — probe CW3/CW4), `#inChangingWorkspace = false`, `resolve()`
/// (HOST-SIDE), `return workspace` (the passthrough — BOTH the gate leg
/// and the tail leg return the input — probe CW1/CW2). The `log` seam
/// mirrors the call-site shape `("Changing workspace to",
/// workspace?.uuid)` — the uuid leg is `None` for the undefined
/// workspace (probe CW5 — NO workspace gate; the optional chaining
/// yields undefined). The perform/update seams return `Result` (the
/// JS throw legs — the manager_getters.rs:392 `load_workspaces`
/// Result-seam precedent); a perform rejection SKIPS the update call
/// (probe CW3). The `set_in_changing_workspace` seam is `FnMut` —
/// EXACTLY TWO calls on the enabled leg (true then false — probe CW8),
/// ZERO on the gate leg. QUIRKS (recorded, NOT fixed): (1) the log
/// call sits INSIDE the JS try but `console.debug` is non-throwing —
/// the port models log as an infallible seam; (2) the tail is EMPTY
/// at :1583/:2894/:2974/:3175/:3247 — the options objects at :962
/// and :1978 are host-built handles; (3) the context reset + `resolve()`
/// ordering relative to the port body is host-owned (the awaits).
/// The 10-argument fan-out — the B090 / tracker_ops.rs:91
/// `#[allow(clippy::too_many_arguments)]` precedent. Probes
/// b404_probe.js CW1-CW9.
#[allow(clippy::too_many_arguments)]
pub fn change_workspace(
    workspace: Option<Workspace>,
    workspace_enabled: bool,
    args: &[WorkspaceChangeOptions],
    animations: &[u64],
    complete_animation: impl Fn(u64),
    mut set_in_changing_workspace: impl FnMut(bool),
    log: impl FnOnce(&str, Option<&str>),
    perform_workspace_change: impl FnOnce(
        Option<&Workspace>,
        &[WorkspaceChangeOptions],
    ) -> Result<(), String>,
    update_workspaces_change_context_menu: impl FnOnce() -> Result<(), String>,
    log_error: impl FnOnce(&str, String),
) -> Option<Workspace> {
    // JS :1985-1987 — if (!this.workspaceEnabled) { return workspace; }
    if !workspace_enabled {
        return workspace;
    }
    // JS :1988 — this.finishSwitchAnimations();
    finish_switch_animations(animations, complete_animation);
    // JS :1989 — await this.#currentSpaceSwitchContext.promise;
    // JS :1990-1994 — Promise.withResolvers + context reset — HOST-SIDE.
    // JS :1995 — this.#inChangingWorkspace = true;
    set_in_changing_workspace(true);
    // JS :1996-2003 — try { ... } catch (e) { console.error(...); }
    // JS :1997 — this.log("Changing workspace to", workspace?.uuid);
    let ws_uuid = workspace.as_ref().map(|w| w.uuid.as_str());
    log("Changing workspace to", ws_uuid);
    // JS :1998 — await this.#performWorkspaceChange(workspace, ...args);
    // (the Q2730 NS row — the seam; the Result models the JS throw.)
    // JS :1999 — this.updateWorkspacesChangeContextMenu();
    // (the Q2753 NS row — the seam.)
    match perform_workspace_change(workspace.as_ref(), args) {
        Ok(()) => {
            if let Err(e) = update_workspaces_change_context_menu() {
                // JS :2001 — console.error("gZenWorkspaces: Error changing workspace", e);
                log_error("gZenWorkspaces: Error changing workspace", e);
            }
        }
        Err(e) => {
            // JS :2001 — console.error("gZenWorkspaces: Error changing workspace", e);
            log_error("gZenWorkspaces: Error changing workspace", e);
        }
    }
    // JS :2004 — this.#inChangingWorkspace = false;
    set_in_changing_workspace(false);
    // JS :2005 — resolve(); — HOST-SIDE.
    // JS :2006 — return workspace;
    workspace
}

/// Clean-room port: the CLI workspace switcher
/// (`changeWorkspaceFromCommandLine(workspaceMatch)`,
/// `src/zen/spaces/ZenSpaceManager.mjs:1958-1982`, Q2725 — size 25):
/// the EARLY resolve (`resolveWorkspaceFromCLIString` — the Q2680 DONE
/// port behind an opaque `FnMut` seam — the family convention: the
/// second resolve call at :1970-1971 makes it MULTI-CALL — the
/// welcome_ops precedent), `movedEarly = !!early && early.uuid !==
/// this.activeWorkspace` (probe CLI1), the early `activeWorkspace`
/// write through the VALIDATING setter (`:740-754` — unknown uuid
/// falls back to `spaces[0]?.uuid || ""`, same value no-ops,
/// `privateWindowOrDisabled` skips the prefs write — HOST-SIDE, the
/// seam carries the intent), `await this.promiseInitialized`
/// (HOST-SIDE — between the write and the re-resolve), the lazy
/// `early ?? resolve(...)` re-resolve (probe CLI3/CLI5 — the second
/// call fires ONLY when early is null), the null gate (:1972-1974),
/// then the TWO switch legs: `movedEarly` → `changeWorkspace(workspace,
/// { alwaysChange: true })` — the options object built VERBATIM
/// (probe CLI1/CLI6); ELSE `workspace.uuid !== this.activeWorkspace` →
/// `changeWorkspaceWithID(workspace.uuid)` — fire-and-forget (probe
/// CLI3). KEY STRUCTURAL FACT (probe CLI6/CLI8 — the probe corrected
/// the initial pin): the else-if leg is reachable ONLY when
/// `movedEarly` is false — which for a non-null early means
/// `early.uuid === activeWorkspace` (then the else-if compares the
/// SAME value → false → no call); so `changeWorkspaceWithID` fires
/// ONLY via the re-resolve leg with a differing uuid. The read2
/// comparison uses the INPUT `active_workspace` — no write happened
/// on that leg (probe CLI8). QUIRKS (recorded, NOT fixed): (1) the
/// comment at :1959-1962 — the early write exists so the destination
/// is active before the first await; (2) no return value — undefined
/// on every leg; (3) the `await promiseInitialized` ordering is
/// host-owned. NAMING: the `change_workspace` /
/// `change_workspace_with_id` seam parameters SHADOW the same-named
/// free fns — the `_should_show_tab` Q2747/B387 precedent (the ports
/// never call the free fns; the seams are the JS delegates).
pub fn change_workspace_from_command_line(
    workspace_match: &str,
    active_workspace: &str,
    mut resolve_workspace_from_clistring: impl FnMut(&str) -> Option<CliWorkspaceCandidate>,
    set_active_workspace: impl FnOnce(&str),
    change_workspace: impl FnOnce(Option<CliWorkspaceCandidate>, &[WorkspaceChangeOptions]),
    change_workspace_with_id: impl FnOnce(&str),
) {
    // JS :1963 — const early = this.resolveWorkspaceFromCLIString(workspaceMatch);
    let early = resolve_workspace_from_clistring(workspace_match);
    // JS :1964 — const movedEarly = !!early && early.uuid !== this.activeWorkspace;
    let moved_early = early.as_ref().is_some_and(|w| w.uuid != active_workspace);
    // JS :1965-1967 — if (movedEarly) { this.activeWorkspace = early.uuid; }
    if moved_early {
        if let Some(w) = early.as_ref() {
            set_active_workspace(&w.uuid);
        }
    }
    // JS :1969 — await this.promiseInitialized; — HOST-SIDE.
    // JS :1970-1971 — const workspace = early ?? this.resolveWorkspaceFromCLIString(workspaceMatch);
    let workspace = match early {
        Some(w) => Some(w),
        None => resolve_workspace_from_clistring(workspace_match),
    };
    // JS :1972-1974 — if (!workspace) { return; }
    let workspace = match workspace {
        Some(w) => w,
        None => return,
    };
    // JS :1975-1981 — the two switch legs (movedEarly FIRST).
    if moved_early {
        // JS :1977 — await this.changeWorkspace(workspace, { alwaysChange: true });
        change_workspace(
            Some(workspace),
            &[WorkspaceChangeOptions {
                on_init: false,
                always_change: true,
                while_scrolling: false,
            }],
        );
    } else if workspace.uuid != active_workspace {
        // JS :1980 — await this.changeWorkspaceWithID(workspace.uuid);
        change_workspace_with_id(&workspace.uuid);
    }
    // (no return statement — undefined on every leg.)
}

/// Clean-room carrier: one tab's position input for `fix_tab_positions`
/// — the `id` handle, the `group_chain` (the tab's group walk,
/// INNERMOST-FIRST: `chain[0]` = `tab.group`, `chain[n-1]` = the
/// outermost — the host flattens the DOM `.group` walk; the JS
/// recursion discovers the chain dynamically), and the
/// `zen-empty-tab` attribute presence (`hasAttribute`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabPositionInput {
    pub id: u64,
    pub group_chain: Vec<u64>,
    pub zen_empty_tab: bool,
}

/// Clean-room carrier: one tab's computed positions — `index` (the
/// `_index` assignment, ALWAYS made — `tPos++`) and `p_pos` (the
/// `_pPos` assignment — `None` when the `zen-empty-tab` attribute is
/// present; the JS leaves the property UNTOUCHED then).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TabPositionResult {
    pub tab_id: u64,
    pub index: i64,
    pub p_pos: Option<i64>,
}

/// Clean-room carrier: one group's computed `_pPos` assignment
/// (first-encounter wins; the order = the assignment order across
/// the whole loop — the host applies them in order).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GroupPositionResult {
    pub group_id: u64,
    pub p_pos: i64,
}

/// Clean-room carrier: the `fix_tab_positions` outcome — the tab
/// assignments (in tab order) + the group assignments (in
/// assignment order).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FixTabPositionsOutcome {
    pub tabs: Vec<TabPositionResult>,
    pub groups: Vec<GroupPositionResult>,
}

/// Clean-room port: the folder-recursion helper (`recurseFolder(tab)`,
/// `src/zen/spaces/ZenSpaceManager.mjs:2115-2123`, Q2733 — size 9 —
/// the NESTED arrow inside `#fixTabPositions`; the queue row is
/// UNIQUE — the named free-fn port flips it, the Q0602-Q0605
/// lambda-cluster SKIP precedent NOT needed). The JS recursion is
/// POST-ORDER: `recurseFolder(X)` first recurses into `X.group`,
/// THEN assigns `X.group._pPos` — for a tab's chain `[G, H]`
/// (G = the direct group, H = G.group) the H assignment happens in
/// the `recurseFolder(G)` frame FIRST, the G assignment in the
/// `recurseFolder(tab)` frame SECOND — OUTERMOST FIRST (probe RF1:
/// chain `[10, 20, 30]` assigns I=30, H=20, G=10). The port models
/// the host-flattened chain: iterate it in REVERSE (outermost
/// first); `used_groups` + `p_pos` are the closure state passed
/// explicitly (`&mut` — the shared-across-tabs semantics: first
/// encounter wins, probe RF2; the continuation, probe RF3). The
/// assignment VALUE is the pre-increment `pPos` (`_pPos = pPos++`).
/// QUIRKS (recorded, NOT fixed): (1) the chain flattening is a
/// host-side DOM walk (the JS recursion discovers it per level);
/// (2) the group `_pPos` writes are host-applied from the returned
/// assignments (the JS mutates the group objects in place).
pub fn recurse_folder(
    chain: &[u64],
    used_groups: &mut Vec<u64>,
    p_pos: &mut i64,
) -> Vec<GroupPositionResult> {
    let mut assignments: Vec<GroupPositionResult> = Vec::new();
    // JS :2116-2122 — the post-order walk, outermost first.
    for id in chain.iter().rev() {
        // JS :2118 — if (!usedGroups.has(tab.group.id)) {
        if !used_groups.contains(id) {
            // JS :2119 — usedGroups.add(tab.group.id);
            used_groups.push(*id);
            // JS :2120 — tab.group._pPos = pPos++;
            assignments.push(GroupPositionResult {
                group_id: *id,
                p_pos: *p_pos,
            });
            *p_pos += 1;
        }
    }
    assignments
}

/// Clean-room port: the tab-position fixer (`#fixTabPositions()`,
/// `src/zen/spaces/ZenSpaceManager.mjs:2105-2131`, Q2732 — size 27 —
/// the PRIVATE method; the issue-10157 comment at :2106 recorded):
/// the `tabContainer` presence gate fires `_invalidateCachedTabs()`
/// BEFORE the positions (probe FP1/FP2 — the seam + the bool gate);
/// `gBrowser.tabs` is the host-side snapshot (the parameter); the
/// shared state — `usedGroups` Set + `tPos`/`pPos` counters —
/// spans the WHOLE loop; per tab: `recurseFolder(tab)` (the Q2733
/// port — the group assignments flow into the outcome FIRST), then
/// `_index = tPos++` (EVERY tab — probe FP9), then `_pPos = pPos++`
/// ONLY for the non-`zen-empty-tab` tabs (probe FP4/FP5). The
/// interleaving (groups consume `pPos` BEFORE the tab's own `_pPos`
/// — probe FP8) and the mixed multi-tab order (probe FP10) are
/// pinned. The value-out convention (the B403 precedent): the
/// assignments are RETURNED (the host applies them to the live tab
/// objects) — NO `&mut` carrier. QUIRKS (recorded, NOT fixed): (1)
/// `_index` is used for the session store, not for folders (the
/// :2113 comment); (2) the `usedGroups` Set membership is a
/// `Vec::contains` scan (order-independent — behaviourally equal);
/// (3) the group `_pPos` assignment order across tabs follows the
/// tab order (probe FP10). The `t_pos` counter mirrors the JS
/// `tab._index = tPos++` post-increment VERBATIM (the increment is
/// interleaved with the group recursion — NOT a plain iteration
/// index) — the selector_ops.rs:784
/// `#[allow(clippy::explicit_counter_loop)]` precedent.
#[allow(clippy::explicit_counter_loop)]
pub fn fix_tab_positions(
    tabs: &[TabPositionInput],
    has_tab_container: bool,
    invalidate_cached_tabs: impl FnOnce(),
) -> FixTabPositionsOutcome {
    // JS :2107-2109 — if (this.tabContainer) { this.tabContainer._invalidateCachedTabs(); }
    if has_tab_container {
        invalidate_cached_tabs();
    }
    // JS :2111 — const tabs = gBrowser.tabs; — HOST-SIDE snapshot.
    // JS :2112 — const usedGroups = new Set();
    let mut used_groups: Vec<u64> = Vec::new();
    // JS :2113 — let tPos = 0; // _index is used for the session store
    // JS :2114 — let pPos = 0; // _pPos is used for the pinned tabs manager
    let mut t_pos: i64 = 0;
    let mut p_pos: i64 = 0;
    let mut tab_results: Vec<TabPositionResult> = Vec::new();
    let mut group_results: Vec<GroupPositionResult> = Vec::new();
    for tab in tabs {
        // JS :2124 — recurseFolder(tab);
        group_results.extend(recurse_folder(
            &tab.group_chain,
            &mut used_groups,
            &mut p_pos,
        ));
        // JS :2125 — tab._index = tPos++;
        let index = t_pos;
        t_pos += 1;
        // JS :2126-2128 — if (!tab.hasAttribute("zen-empty-tab")) {
        //                    tab._pPos = pPos++;
        //                  }
        let p = if tab.zen_empty_tab {
            None
        } else {
            let v = p_pos;
            p_pos += 1;
            Some(v)
        };
        tab_results.push(TabPositionResult {
            tab_id: tab.id,
            index,
            p_pos: p,
        });
    }
    FixTabPositionsOutcome {
        tabs: tab_results,
        groups: group_results,
    }
}

/// Clean-room carrier: one tab's selection facts for
/// `on_before_tab_select` — the `handle` (the tab identity for the
/// glance seam), the `zen-workspace-id` attribute value (`None` =
/// the attribute MISSING — `getAttribute` returns null), and the
/// `zen-empty-tab` / `zen-essential` attribute presences
/// (`hasAttribute`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabSelectFacts {
    pub handle: u64,
    pub zen_workspace_id: Option<String>,
    pub has_zen_empty_tab: bool,
    pub has_zen_essential: bool,
}

/// Clean-room port: the pre-selection workspace guard
/// (`onBeforeTabSelect(aTab)`,
/// `src/zen/spaces/ZenSpaceManager.mjs:2607-2626`, Q2746 — size 20):
/// the gate `#inChangingWorkspace || !aTab` → false (probe BS1/BS2 —
/// the `!aTab` falsy leg covers null/undefined); the `tabSpace`
/// TRUTHINESS gate — the `""` attribute value is FALSY, behaving
/// like a missing attribute (probe BS4 — QUIRK); the strict
/// `tabSpace !== this.activeWorkspace` comparison (probe BS5); the
/// `zen-empty-tab` / `zen-essential` exclusions (probe BS6/BS7);
/// then the side-effect triple in JS order: the glance call
/// (`gZenGlanceManager.getTabOrGlanceParent` — the Q1296 DONE port
/// is cross-module with an incompatible Tab type — the opaque
/// `FnOnce(u64) -> u64` handle seam; probe BS9), the
/// `lastSelectedWorkspaceTabs[tabSpace] = <glance>` map write (the
/// `remember_last_selected` seam — the property is host state, 0
/// queue rows; the seam keeps the JS ORDER inside the port — the
/// write precedes the switch call), the `changeWorkspaceWithID(tabSpace)`
/// fire-and-forget (probe BS8/BS10 — the exact string); the return
/// value `true` (probe BS8) / `false` (all gate legs). QUIRKS
/// (recorded, NOT fixed): (1) the `""` truthiness quirk; (2) the
/// `changeWorkspaceWithID` call is NOT awaited (fire-and-forget —
/// the async prefix `getWorkspaceFromId` runs synchronously); (3)
/// the comment at :2609-2611 — the checks are skipped mid-switch.
pub fn on_before_tab_select(
    in_changing_workspace: bool,
    a_tab: Option<&TabSelectFacts>,
    active_workspace: &str,
    get_tab_or_glance_parent: impl FnOnce(u64) -> u64,
    remember_last_selected: impl FnOnce(&str, u64),
    change_workspace_with_id: impl FnOnce(&str),
) -> bool {
    // JS :2608-2612 — if (this.#inChangingWorkspace || !aTab) { return false; }
    let tab = match a_tab {
        Some(t) if !in_changing_workspace => t,
        _ => return false,
    };
    // JS :2613 — const tabSpace = aTab.getAttribute("zen-workspace-id");
    // JS :2614-2618 — if (tabSpace && tabSpace !== this.activeWorkspace &&
    //                   !aTab.hasAttribute("zen-empty-tab") &&
    //                   !aTab.hasAttribute("zen-essential")) {
    // (the `tabSpace &&` TRUTHINESS — the "" value is falsy, probe BS4.)
    let space = match tab.zen_workspace_id.as_deref() {
        Some(s)
            if !s.is_empty()
                && s != active_workspace
                && !tab.has_zen_empty_tab
                && !tab.has_zen_essential =>
        {
            s
        }
        _ => return false,
    };
    // JS :2619-2620 — this.lastSelectedWorkspaceTabs[tabSpace] =
    //                   gZenGlanceManager.getTabOrGlanceParent(aTab);
    let glance = get_tab_or_glance_parent(tab.handle);
    remember_last_selected(space, glance);
    // JS :2621 — this.changeWorkspaceWithID(tabSpace); — fire-and-forget.
    change_workspace_with_id(space);
    // JS :2622 — return true;
    true
}

/// Clean-room port: the keyboard workspace switcher
/// (`shortcutSwitchTo(index)`,
/// `src/zen/spaces/ZenSpaceManager.mjs:3441-3449`, Q2777 — size 9):
/// `getWorkspaces()` is the host-side snapshot (the parameter — the
/// B403 live-collection convention); the bounds guard
/// `index >= workspaces.length || index < 0` → early return (probe
/// SS2/SS3/SS4 — the house guard pattern at manager_getters.rs:1822
/// checks the negative leg FIRST so the `as usize` cast is
/// clippy-safe — the `||` commutativity keeps the semantics); the
/// switch leg `await this.changeWorkspace(workspaceToSwitch)` — NO
/// tail args at this call site (the empty slice; probe SS1/SS5 —
/// the exact element) — the result DISCARDED (the JS returns
/// undefined on BOTH legs — probe SS7). QUIRKS (recorded, NOT
/// fixed): (1) the NaN quirk — a JS `NaN` index passes BOTH
/// comparisons (`NaN >= len` and `NaN < 0` are false) →
/// `workspaces[NaN]` = undefined → `changeWorkspace(undefined)`
/// (probe SS6 — a witness; UNREACHABLE from the shortcut source,
/// the port models `i64`); (2) the comment at :3443 — the index may
/// be out of bounds, in which case nothing happens.
pub fn shortcut_switch_to<W>(
    index: i64,
    workspaces: &[W],
    change_workspace: impl FnOnce(&W, &[WorkspaceChangeOptions]),
) {
    // JS :3442 — const workspaces = this.getWorkspaces(); — HOST snapshot.
    // JS :3444-3446 — if (index >= workspaces.length || index < 0) { return; }
    if index < 0 || index as usize >= workspaces.len() {
        return;
    }
    // JS :3448 — const workspaceToSwitch = workspaces[index];
    // JS :3449 — await this.changeWorkspace(workspaceToSwitch);
    change_workspace(&workspaces[index as usize], &[]);
    // (no return statement — undefined on both legs.)
}

/// Clean-room port: the current-workspace tab-visibility wrapper
/// (`#shouldShowTabInCurrentWorkspace(tab)`,
/// `src/zen/spaces/ZenSpaceManager.mjs:2597-2605`, Q2745 — size 9):
/// the cached-workspace lookup (`this.getActiveWorkspaceFromCache()`
/// — the Q2678 DONE chain, :794) + the DELEGATE to `_shouldShowTab`
/// (the Q2747 DONE port at :2036 — the DIRECT call, the same house;
/// the change_workspace Q2726 → finish_switch_animations Q2727
/// precedent). The four delegate arguments: `tab` (the u64 handle),
/// the `currentWorkspace.uuid` + `currentWorkspace.containerTabId`
/// facts (HOST-extracted parameters — the B403 snapshot convention)
/// and `this.getWorkspaces()` (the HOST snapshot — the Q2747 B387
/// collapse: the `workspaces.some(w => w.containerTabId ===
/// parseInt(tabContextId, 10))` membership leg reads ONLY the
/// containerTabId values — the `&[i64]` carrier). The `async`
/// wrapper — the host owns the await (the Q2724 precedent). QUIRKS
/// (recorded, NOT fixed): (1) the JS `currentWorkspace.uuid` on a
/// MISSING cached workspace THROWS (getWorkspaceFromId answers
/// undefined — the :794 chain) — the throw rides host-side; the port
/// receives the extracted facts (the observed caller :1075 is the
/// guarded startup path); (2) the argument ORDER mirrors the delegate
/// signature exactly — the first arguments carry the current-
/// workspace facts. Probe b405_probe.js SW1-SW6.
#[allow(clippy::too_many_arguments)]
#[must_use]
pub fn should_show_tab_in_current_workspace(
    tab: u64,
    workspace_uuid: &str,
    container_id: Option<&str>,
    is_essential: bool,
    tab_workspace_id: Option<&str>,
    tab_context_id: Option<&str>,
    is_glance_tab: bool,
    is_closing: bool,
    container_specific_essentials: bool,
    container_tab_ids: &[i64],
    move_tab_to_workspace: impl FnOnce(u64, &str),
) -> bool {
    // JS :2598 — const currentWorkspace = this.getActiveWorkspaceFromCache();
    // — HOST-SIDE (the facts arrive as workspace_uuid/container_id).
    // JS :2599-2604 — return this._shouldShowTab(tab,
    //     currentWorkspace.uuid, currentWorkspace.containerTabId,
    //     this.getWorkspaces()); — the DIRECT delegate call.
    _should_show_tab(
        tab,
        workspace_uuid,
        container_id,
        is_essential,
        tab_workspace_id,
        tab_context_id,
        is_glance_tab,
        is_closing,
        container_specific_essentials,
        container_tab_ids,
        move_tab_to_workspace,
    )
}

/// Clean-room port: the keyboard workspace shortcut
/// (`changeWorkspaceShortcut(offset = 1, whileScrolling = false,
/// disableWrap = false)`, `src/zen/spaces/ZenSpaceManager.mjs:3324-3346`,
/// Q2771 — size 19): the active-workspace index lookup + the WRAP/CLAMP
/// target math + the `changeWorkspace(nextWorkspace, { whileScrolling })`
/// leg — the answer PASSES THROUGH (R generic — the change_workspace_
/// with_id Q2724 precedent; `async`/`await` models as the sequential
/// chain — the host owns the await). The default parameters (offset = 1,
/// whileScrolling = false, disableWrap = false): the port takes them as
/// TOTAL inputs (the B192 lesson-4 totality precedent — the host
/// applies the defaults). The `workspaces.indexOf(activeWorkspace)`
/// (:3333) COLLAPSES into ONE first-match uuid position (the
/// reorder_workspace B385 precedent — the object identity is
/// unrepresentable with the opaque entry; getActiveWorkspace() is
/// getWorkspaceFromId(this.activeWorkspace) = find-by-uuid, so the
/// position-by-uuid is observationally identical — the duplicate-uuid
/// FIRST wins; the ghost id → -1, probe CS9). The index math runs in
/// the i64 domain (the offset CAN be negative — :3334). QUIRKS
/// (recorded, NOT fixed): (1) the JS `%` keeps the DIVIDEND's sign —
/// a big negative offset stays NEGATIVE after the wrap →
/// `workspaces[negative]` = undefined (probe CS10 — the port answers
/// None); (2) the wrap leg with len == 0 — `(t + 0) % 0` = NaN →
/// `workspaces[NaN]` = undefined (probe CS11 — the port answers
/// None; the clamp leg lands on 0 → also undefined); (3) the extreme
/// offsets beyond the i64 domain — the JS float domain RECORDED the
/// divergence, not modelled (the shortcut_switch_to Q2777 NaN
/// precedent — the observed callers pass small integers). Probe
/// b405_probe.js CS1-CS13.
pub fn change_workspace_shortcut<R>(
    offset: i64,
    while_scrolling: bool,
    disable_wrap: bool,
    workspaces: &[Workspace],
    active_workspace_id: Option<&str>,
    should_wrap_around_navigation: bool,
    change_workspace: impl FnOnce(Option<&Workspace>, &[WorkspaceChangeOptions]) -> R,
) -> R {
    // JS :3330 — let workspaces = this.getWorkspaces(); — HOST snapshot.
    // JS :3331-3333 — let activeWorkspace = this.getActiveWorkspace();
    //     let workspaceIndex = workspaces.indexOf(activeWorkspace); —
    //     the COLLAPSE (the reorder_workspace B385 precedent).
    let workspace_index = active_workspace_id
        .and_then(|id| workspaces.iter().position(|w| w.uuid == id))
        .map_or(-1, |index| index as i64);
    // JS :3335 — let targetIndex = workspaceIndex + offset; — the
    // offset CAN be negative (:3334 — "note: offset can be negative").
    let target_index = workspace_index + offset;
    // JS :3336-3342 — the WRAP leg vs the CLAMP leg.
    let len = workspaces.len();
    let next_workspace = if should_wrap_around_navigation && !disable_wrap {
        // JS :3338 — targetIndex = (targetIndex + workspaces.length) %
        //     workspaces.length — the JS % keeps the DIVIDEND's sign
        //     (probe CS10); len == 0 → NaN → undefined (probe CS11).
        if len == 0 {
            None
        } else {
            let wrapped = (target_index + len as i64) % len as i64;
            if wrapped < 0 {
                None
            } else {
                workspaces.get(wrapped as usize)
            }
        }
    } else {
        // JS :3341 — targetIndex = Math.max(0, Math.min(workspaces.length
        //     - 1, targetIndex)) — the clamp; len == 0 → min(-1, t) <= -1
        //     → max(0, .) = 0 → workspaces[0] = undefined (probe CS11).
        if len == 0 {
            None
        } else {
            workspaces.get(target_index.clamp(0, len as i64 - 1) as usize)
        }
    };
    // JS :3345 — return await this.changeWorkspace(nextWorkspace,
    //     { whileScrolling }); — the B115/B118 literal precedent: the
    //     port BUILDS the options object ({ whileScrolling } — the
    //     other two fields ABSENT → falsy false); the answer
    //     passes through (R generic — the Q2724 precedent).
    let options = [WorkspaceChangeOptions {
        on_init: false,
        always_change: false,
        while_scrolling,
    }];
    change_workspace(next_workspace, &options)
}

/// Host-extracted shape of ONE child of a container for the
/// `#tabsInContainers` walk (`ZenSpaceManager.mjs:3522-3536`).
/// HOST-extracted: `element` = the child tab facts (the Q2710
/// WorkspaceTabFacts carrier — the Q2780 consumer chain), `is_tab` =
/// `gBrowser.isTab(child)`, `is_tab_group` = `gBrowser.isTabGroup
/// (child)`, `group_tabs` = `child.tabs` (the group legs — empty for
/// non-groups; the DOM reads ride host-side).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabsInContainersChild {
    pub element: WorkspaceTabFacts,
    pub is_tab: bool,
    pub is_tab_group: bool,
    pub group_tabs: Vec<WorkspaceTabFacts>,
}

/// Clean-room port: the containers-tab collector (`#tabsInContainers
/// (containers)`, `src/zen/spaces/ZenSpaceManager.mjs:3522-3536`,
/// Q2780 — size 15): the CONTAINER-MAJOR nested walk — each
/// container's children in order; a tab child (`gBrowser.isTab`) is
/// pushed via `#pushTabAndGlance` (the Q2781 NS delegate — the SEAM,
/// the glance logic rides host-side); ELSE a tab-group child
/// (`gBrowser.isTabGroup`) has its `tab.tabs` walked DIRECTLY (NO
/// isTab re-check per group tab — probe TC2); otherwise the child is
/// SKIPPED (probe TC3 — both predicates false). The result is a NEW
/// array (probe TC10); the push seam sees the GROWING list (probe
/// TC9). QUIRKS (recorded, NOT fixed): (1) the None container slots —
/// the Q2710 seam forwards them; the JS `container.children` on
/// undefined THROWS — the host must supply real containers (the
/// Q2710 doc quirk 1); (2) the `#`-private convention is DROPPED
/// (B171); (3) the container handles are host-side — the port walks
/// the extracted children. Probe b405_probe.js TC1-TC10.
#[must_use]
pub fn tabs_in_containers(
    containers: &[Vec<TabsInContainersChild>],
    push_tab_and_glance: impl Fn(&mut Vec<WorkspaceTabFacts>, &WorkspaceTabFacts),
) -> Vec<WorkspaceTabFacts> {
    // JS :3523 — const tabs = [];
    let mut tabs: Vec<WorkspaceTabFacts> = Vec::new();
    // JS :3524-3534 — the nested walk (container-major).
    for container in containers {
        // JS :3525 — for (const tab of container.children) — the
        //     children are HOST-extracted (the DOM read rides
        //     host-side; the container handles stay host-side).
        for child in container {
            // JS :3526-3527 — if (gBrowser.isTab(tab)) { this.
            //     #pushTabAndGlance(tabs, tab); }
            if child.is_tab {
                push_tab_and_glance(&mut tabs, &child.element);
            // JS :3528-3531 — else if (gBrowser.isTabGroup(tab)) {
            //     for (const groupTab of tab.tabs) { this.
            //     #pushTabAndGlance(tabs, groupTab); } } — the group
            //     tabs walk WITHOUT an isTab re-check (probe TC2).
            } else if child.is_tab_group {
                for group_tab in &child.group_tabs {
                    push_tab_and_glance(&mut tabs, group_tab);
                }
            }
        }
    }
    // JS :3535 — return tabs;
    tabs
}

/// Clean-room port: the used-browsers getter (`get allUsedBrowsers()`,
/// `src/zen/spaces/ZenSpaceManager.mjs:3575-3587`, Q2783 — size 13):
/// the NOT-initialized gate returns `gBrowser.browsers`; the
/// initialized leg collects the TRUTHY `tab.linkedBrowser` values over
/// `this.allStoredTabs` (the Q2779 NS getter — the HOST snapshot).
/// QUIRKS (recorded, NOT fixed): (1) the IDENTITY leg — the JS
/// returns the `gBrowser.browsers` ARRAY BY REFERENCE; the observed
/// consumers ONLY iterate (URILoadingHelper.sys.mjs:1033, the
/// TabStateFlusher / SessionStore / PictureInPicture patch sites) —
/// the port CLONES (the workspace_has_icon B118 fold precedent —
/// content-equivalent for every observed consumer; probe AB1);
/// (2) the stored tabs collapse to their linkedBrowser values (the
/// HOST extracts — None = null/undefined FALSY, the truthy gate; the
/// observed values are browser elements or null — probe AB3);
/// (3) the initialized leg is a NEW array (probe AB7). Probe
/// b405_probe.js AB1-AB8.
#[must_use]
pub fn all_used_browsers(
    has_initialized_tabs_strip: bool,
    g_browser_browsers: &[u64],
    all_stored_tabs: &[Option<u64>],
) -> Vec<u64> {
    // JS :3576-3578 — if (!this._hasInitializedTabsStrip) { return
    //     gBrowser.browsers; } — the IDENTITY fold (quirk 1).
    if !has_initialized_tabs_strip {
        return g_browser_browsers.to_vec();
    }
    // JS :3579-3585 — const browsers = []; for (const tab of
    //     this.allStoredTabs) { const browser = tab.linkedBrowser;
    //     if (browser) { browsers.push(browser); } } — the truthy
    //     filter (quirk 2) preserves the source ORDER (probe AB4).
    all_stored_tabs
        .iter()
        .filter_map(|browser| *browser)
        .collect()
}

/// Clean-room port: the browser-switch wrapper (`switchIfNeeded
/// (browser)`, `src/zen/spaces/ZenSpaceManager.mjs:3603-3606`, Q2786 —
/// size 4): resolve the tab via `gBrowser.getTabForBrowser(browser)`
/// then `await this.switchTabIfNeeded(tab)` (the Q2787 DONE port —
/// tab_switch.rs:109 — the SEAM: the SwitchTabInput fan-out rides the
/// host wiring). The tab handles are opaque u64 (the _should_show_tab
/// convention — the media get_tab_for_browser Option<u64> precedent).
/// QUIRKS (recorded, NOT fixed): (1) a NULL tab is forwarded AS-IS
/// (probe SI6 — the guard lives INSIDE switchTabIfNeeded, not here);
/// (2) the switchTabIfNeeded answer is DISCARDED (NO return — probe
/// SI7 — the JS has no return statement); (3) the `async`/`await` —
/// the host owns the await (the Q2724 precedent). Probe b405_probe.js
/// SI1-SI7.
pub fn switch_if_needed(
    browser: u64,
    get_tab_for_browser: impl FnOnce(u64) -> Option<u64>,
    switch_tab_if_needed: impl FnOnce(Option<u64>),
) {
    // JS :3604 — const tab = gBrowser.getTabForBrowser(browser);
    let tab = get_tab_for_browser(browser);
    // JS :3605 — await this.switchTabIfNeeded(tab); — the answer
    // discarded (quirk 2).
    switch_tab_if_needed(tab);
}

/// Clean-room `#fireSpaceUIUpdate()` — original
/// `src/zen/spaces/ZenSpaceManager.mjs:2813-2820` (Q2750 — B216,
/// the constant-contract pair half). The event dispatch: the
/// VERBATIM event name «ZenWorkspacesUIUpdate» (:2815), the
/// VERBATIM bubbles: true (:2816) and the activeIndex detail = the
/// activeWorkspace fact (:2817). The CustomEvent construction and
/// the window.dispatchEvent ride the dispatch leg (the host owns
/// the window). Canonical name: `fire_space_uiupdate` — the
/// precheck tokenizer collapses UI+Update into ONE token (the
/// canonical-name contract). Probe b216_probe.js P1.
pub fn fire_space_uiupdate(
    active_workspace: i64,
    dispatch_event_leg: impl FnOnce(&str, bool, i64),
) {
    // JS :2814-2819 — window.dispatchEvent(new CustomEvent(
    //   "ZenWorkspacesUIUpdate", {
    //     bubbles: true,
    //     detail: { activeIndex: this.activeWorkspace },
    //   }));
    dispatch_event_leg("ZenWorkspacesUIUpdate", true, active_workspace);
}

/// Clean-room `resetEssentialsPosition()` — original
/// `src/zen/spaces/ZenSpaceManager.mjs:2295-2301` (Q2738 — B216,
/// the constant-contract pair half). The essentials reset: the
/// VERBATIM selector «#zen-essentials .zen-essentials-container»
/// (:2297) lookup leg, then the VERBATIM «transform» property leg
/// for EACH container in iteration order (:2299 — for..of). The
/// document.querySelectorAll is the lookup leg; the style
/// removeProperty is the remove leg (FnMut — N calls; the B212
/// clear_list_leg precedent). Probe b216_probe.js P2.
pub fn reset_essentials_position(
    containers_lookup_leg: impl FnOnce(&str) -> Vec<u64>,
    mut remove_transform_leg: impl FnMut(u64, &str),
) {
    // JS :2296-2298 — for (const container of document.querySelectorAll(
    //   "#zen-essentials .zen-essentials-container"))
    let containers = containers_lookup_leg("#zen-essentials .zen-essentials-container");
    for container in containers {
        // JS :2299 — container.style.removeProperty("transform");
        remove_transform_leg(container, "transform");
    }
}

/// Clean-room `#pushTabAndGlance()` — original
/// `src/zen/spaces/ZenSpaceManager.mjs:3538-3546` (Q2781 — B217,
/// the tab-list pair half). The tab-list push: the tab goes in
/// FIRST unconditionally (:3539), then — if the tab HAS the
/// VERBATIM «glance-id» attribute (:3540) — the glance element
/// found by the VERBATIM selector «.tabbrowser-tab[glance-id]»
/// (:3541) is pushed too, but only when found (:3542 — the
/// querySelector null-guard). The `tabs` list is caller-owned and
/// MUTATED in place (JS `tabs.push` — the &mut Vec seam); the
/// glance may EQUAL the tab handle (probe T7 — the JS pushes the
/// querySelector answer as-is, no dedup). Probe b217_probe.js P1.
pub fn push_tab_and_glance(
    tabs: &mut Vec<u64>,
    tab: u64,
    has_glance_id_leg: impl FnOnce(u64, &str) -> bool,
    query_glance_leg: impl FnOnce(u64, &str) -> Option<u64>,
) {
    // JS :3539 — tabs.push(tab);
    tabs.push(tab);
    // JS :3540 — if (tab.hasAttribute("glance-id")) {
    if has_glance_id_leg(tab, "glance-id") {
        // JS :3541 — const glance = tab.querySelector(
        //   ".tabbrowser-tab[glance-id]");
        let glance = query_glance_leg(tab, ".tabbrowser-tab[glance-id]");
        // JS :3542 — if (glance) {
        if let Some(glance) = glance {
            // JS :3543 — tabs.push(glance);
            tabs.push(glance);
        }
    }
}

/// Clean-room `getTabsToExclude()` — original
/// `src/zen/spaces/ZenSpaceManager.mjs:3427-3439` (Q2776 — B217,
/// the tab-list pair half). The exclude filter: read the two
/// VERBATIM attributes of aTab — «zen-workspace-id» (:3428, the
/// NULL passthrough — getAttribute answers null and there is NO
/// fallback) and «usercontextid» (:3429, the «0» fallback — the
/// ?? operator; the fallbacks are ASYMMETRIC) — then filter the
/// caller-owned tab list: a tab stays when `!_shouldShowTab(tab,
/// tabWorkspaceId, containerId)` (:3432-3436 — the workspaceCache
/// 4th argument rides the should_show_leg closure) AND
/// `!tab.hasAttribute("zen-empty-tab")` (:3437). Probe b217_probe.js
/// P2.
pub fn get_tabs_to_exclude(
    a_tab: u64,
    get_attribute_leg: impl Fn(u64, &str) -> Option<String>,
    tabs: &[u64],
    should_show_leg: impl Fn(u64, Option<&str>, &str) -> bool,
    is_empty_tab_leg: impl Fn(u64) -> bool,
) -> Vec<u64> {
    // JS :3428 — const tabWorkspaceId = aTab.getAttribute(
    //   "zen-workspace-id");
    let tab_workspace_id = get_attribute_leg(a_tab, "zen-workspace-id");
    // JS :3429 — const containerId = aTab.getAttribute(
    //   "usercontextid") ?? "0";
    let container_id = get_attribute_leg(a_tab, "usercontextid").unwrap_or_else(|| "0".to_string());
    // JS :3430-3438 — return gBrowser.tabs.filter(
    //   tab => !this._shouldShowTab(...) &&
    //     !tab.hasAttribute("zen-empty-tab"));
    tabs.iter()
        .copied()
        .filter(|tab| {
            // JS :3432-3436 — !this._shouldShowTab(
            //   tab, tabWorkspaceId, containerId, this._workspaceCache)
            !should_show_leg(*tab, tab_workspace_id.as_deref(), &container_id)
                // JS :3437 — && !tab.hasAttribute("zen-empty-tab")
                && !is_empty_tab_leg(*tab)
        })
        .collect()
}

/// Clean-room `_invalidateBookmarkContainers()` — original
/// `src/zen/spaces/ZenSpaceManager.mjs:2828-2837` (Q2752 — B218,
/// the invalidation & propagation pair half). The bookmark-menu
/// invalidation: iterate the VERBATIM menu-id list (the
/// index-based for-loop with the cached length — :2829), look up
/// each element (:2830), and when the element AND its `_placesView`
/// property are both truthy (:2831 — the two falsy checks skip only
/// THAT menu, the loop CONTINUES) invalidate the container with the
/// `_resultNode` property (:2832-2833). The JS reads `_placesView`
/// TWICE (the guard :2831 + the assignment :2832) — the port keeps
/// the two reads as two legs. The tail `BookmarkingUI
/// .updateEmptyToolbarMessage()` (:2836) is UNCONDITIONAL — exactly
/// one call even on an EMPTY menu list or all-skipped. Canonical
/// name: `invalidate_bookmark_containers` — the precheck tokenizer
/// strips the leading underscore. Probe b218_probe.js P1.
pub fn invalidate_bookmark_containers(
    bookmark_menus: &[String],
    get_element_by_id_leg: impl Fn(&str) -> Option<u64>,
    has_places_view_leg: impl Fn(u64) -> bool,
    get_places_view_leg: impl Fn(u64) -> u64,
    get_result_node_leg: impl Fn(u64) -> u64,
    mut invalidate_container_leg: impl FnMut(u64, u64),
    update_empty_toolbar_leg: impl FnOnce(),
) {
    // JS :2829 — for (let i = 0, len = this.bookmarkMenus.length;
    //   i < len; i++) — the cached length; no in-loop mutation, so
    //   the slice iteration is equivalent.
    for menu in bookmark_menus {
        // JS :2830 — const element = document.getElementById(
        //   this.bookmarkMenus[i]);
        if let Some(element) = get_element_by_id_leg(menu) {
            // JS :2831 — if (element && element._placesView) { —
            //   the _placesView read #1 (the guard)
            if has_places_view_leg(element) {
                // JS :2832 — const placesView = element._placesView;
                //   — the _placesView read #2 (the assignment)
                let places_view = get_places_view_leg(element);
                // JS :2833 — placesView.invalidateContainer(
                //   placesView._resultNode);
                let result_node = get_result_node_leg(places_view);
                invalidate_container_leg(places_view, result_node);
            }
        }
    }
    // JS :2836 — BookmarkingUI.updateEmptyToolbarMessage();
    update_empty_toolbar_leg();
}

/// Clean-room `#propagateWorkspaceData()` — original
/// `src/zen/spaces/ZenSpaceManager.mjs:1556-1566` (Q2706 — B218,
/// the invalidation & propagation pair half). The workspace-data
/// propagation: the guard pair — `!hasInitialized ||
/// privateWindowOrDisabled` → EARLY RETURN before anything
/// (:1557-1559); then the VERBATIM event name «ZenWorkspaceDataChanged»
/// with the VERBATIM bubbles: true (:1560-1561 — NO detail, unlike
/// the B216 fire_space_uiupdate event); then the sync leg with the
/// `??` fallback (:1563-1564): `aSpaceData ?? this._workspaceCache`
/// — the fallback fires ONLY on None; `Some(empty)` passes THROUGH
/// (the `??` is NOT `||`). The default parameter `aSpaceData = null`
/// maps to `Option::None`. Probe b218_probe.js P2.
pub fn propagate_workspace_data(
    has_initialized: bool,
    private_window_or_disabled: bool,
    a_space_data: Option<&[Workspace]>,
    workspace_cache: &[Workspace],
    dispatch_event_leg: impl FnOnce(&str, bool),
    propagate_to_windows_leg: impl FnOnce(&[Workspace]),
) {
    // JS :1557-1559 — if (!this.#hasInitialized ||
    //   this.privateWindowOrDisabled) { return; }
    if !has_initialized || private_window_or_disabled {
        return;
    }
    // JS :1560-1562 — window.dispatchEvent(new CustomEvent(
    //   "ZenWorkspaceDataChanged"), { bubbles: true });
    dispatch_event_leg("ZenWorkspaceDataChanged", true);
    // JS :1563-1565 — window.gZenWindowSync
    //   .propagateWorkspacesToAllWindows(aSpaceData ?? this._workspaceCache);
    propagate_to_windows_leg(a_space_data.unwrap_or(workspace_cache));
}

/// Clean-room `#setupAppCommandHandlers()` — original
/// `src/zen/spaces/ZenSpaceManager.mjs:629-642` (Q2665 — B219,
/// the setup pair half). The AppCommand listener registration in
/// the FIXED ORDER (:630 comment — the remove exists so that the
/// own handler runs BEFORE the original): (1) remove the original
/// handler (:631), (2) add the own handler first (:634-638),
/// (3) re-add the original handler (:641). The VERBATIM event name
/// «AppCommand» and the VERBATIM capture: true ride ALL THREE legs;
/// the handler identities (the ambient HandleAppCommandEvent and the
/// bound own handler) are host-side closure captures. NO guards —
/// all three operations are UNCONDITIONAL. Probe b219_probe.js P1.
pub fn setup_app_command_handlers(
    remove_handler_leg: impl FnOnce(&str, bool),
    add_own_handler_leg: impl FnOnce(&str, bool),
    readd_original_handler_leg: impl FnOnce(&str, bool),
) {
    // JS :631 — window.removeEventListener("AppCommand",
    //   HandleAppCommandEvent, true);
    remove_handler_leg("AppCommand", true);
    // JS :634-638 — window.addEventListener("AppCommand",
    //   this._handleAppCommand.bind(this), true);
    add_own_handler_leg("AppCommand", true);
    // JS :641 — window.addEventListener("AppCommand",
    //   HandleAppCommandEvent, true);
    readd_original_handler_leg("AppCommand", true);
}

/// Clean-room `#initializeWorkspaceTabContextMenus()` — original
/// `src/zen/spaces/ZenSpaceManager.mjs:3348-3362` (Q2772 — B219,
/// the setup pair half). The context-menu command disabling: under
/// the `privateWindowOrDisabled` guard (:3349) the VERBATIM
/// three-command list (:3350-3354) is iterated; each command is
/// looked up (:3356) and — when the element EXISTS (:3357 — the
/// falsy-guard skips only that command, the loop continues) — gets
/// the VERBATIM attribute «disabled» with the VERBATIM value true
/// (:3358). Probe b219_probe.js P2.
pub fn initialize_workspace_tab_context_menus(
    private_window_or_disabled: bool,
    get_element_by_id_leg: impl Fn(&str) -> Option<u64>,
    mut set_attribute_leg: impl FnMut(u64, &str, bool),
) {
    // JS :3349 — if (this.privateWindowOrDisabled) {
    if private_window_or_disabled {
        // JS :3350-3354 — const commandsToDisable = [...]
        // JS :3355-3360 — commandsToDisable.forEach(cmd => {...})
        for cmd in COMMANDS_TO_DISABLE {
            // JS :3356 — const element = document.getElementById(cmd);
            if let Some(element) = get_element_by_id_leg(cmd) {
                // JS :3357-3358 — if (element) {
                //   element.setAttribute("disabled", true); }
                set_attribute_leg(element, "disabled", true);
            }
        }
    }
}

/// The VERBATIM three-command list of the context-menu disabling
/// (original `src/zen/spaces/ZenSpaceManager.mjs:3350-3354`).
const COMMANDS_TO_DISABLE: [&str; 3] = [
    "cmd_zenOpenFolderCreation",
    "cmd_zenOpenWorkspaceCreation",
    "zen-context-menu-new-folder-toolbar",
];

/// Clean-room `#deleteAllUnpinnedTabsInWorkspace(tabs)` — original
/// `src/zen/spaces/ZenSpaceManager.mjs:1750-1763` (Q2713 — B220,
/// the tab-ops pair half). The guard-first deletion: (1) the warn
/// guard (:1751-1756 — `gBrowser.warnAboutClosingTabs(tabs.length,
/// window.Tabbrowser.closingTabsEnum.OTHER)`; the seam receives the
/// COUNT — the enum literal `OTHER` is ambient host-side, the
/// Q2714 P1b host-wiring precedent); (2) guard-fail EARLY return
/// false (:1757 — the remove NEVER runs, short-circuit witness);
/// (3) `gBrowser.removeTabs` EXACTLY ONCE, UNCONDITIONAL (:1759-
/// 1761 — even for an EMPTY list, the Q2714 P9 precedent); the
/// options literal `{ closeWindowWithLastTab: false }` is host-side
/// (the seam receives the slice only); (4) return true (:1762).
/// QUIRKS (recorded, NOT fixed): the guard is the ONLY exit path —
/// no other conditions; the return domain is exactly {false, true}
/// (probe b220_probe.js P1 — D1-D7).
#[must_use]
pub fn delete_all_unpinned_tabs_in_workspace(
    tabs: &[u64],
    warn_about_closing_tabs: impl FnOnce(usize) -> bool,
    remove_tabs: impl FnOnce(&[u64]),
) -> bool {
    // JS :1751-1756 — if (!gBrowser.warnAboutClosingTabs(
    //   tabs.length, window.Tabbrowser.closingTabsEnum.OTHER)) {
    if !warn_about_closing_tabs(tabs.len()) {
        // JS :1757 — return false;
        return false;
    }
    // JS :1759-1761 — gBrowser.removeTabs(tabs,
    //   { closeWindowWithLastTab: false }); — the options literal
    //   is host-side (the seam receives the slice — the Q2714 P1b
    //   precedent); UNCONDITIONAL (P4b/D4b).
    remove_tabs(tabs);
    // JS :1762 — return true;
    true
}

/// Clean-room `contextChangeContainerTab(event)` — original
/// `src/zen/spaces/ZenSpaceManager.mjs:3253-3265` (Q2766 — B220,
/// the tab-ops pair half). The context-menu container-tab mutation:
/// (1) the private-field flag `_organizingWorkspaceStrip` is set
/// FIRST, UNCONDITIONALLY (:3254 — the space_element.rs set_watched
/// private-write leg precedent); (2) the workspace lookup by STRICT
/// `uuid ===` equality (:3256-3259 — the
/// `#contextMenuData?.workspaceId || this.activeWorkspace`
/// resolution is a `||` falsy collapse, host-side per the Q2715
/// precedent — the resolved id rides in); (3)
/// `parseInt(event.target.getAttribute("data-usercontextid"))`
/// (:3260-3262 — the attribute name VERBATIM; the parse seam
/// receives the raw Option — None = NaN/absent, the
/// gradient_generator parse-float seam precedent — and RUNS BEFORE
/// the throw leg, the JS line order); (4) on a FOUND workspace the
/// containerTabId assignment (:3263 — the `+ 0` is a numeric no-op,
/// RECORDED; the JS number domain — NaN/negative — is wider than
/// the usize field, so the assignment rides on the seam receiving
/// the parsed value) and `saveWorkspace(workspace)` (:3264 — the
/// ONE-argument call; the insert ids default null). NOT-found leg:
/// the JS throws a TypeError on the :3263 property write — the
/// port is TOTAL (no assign/save; the handle_tab_before_remove /
/// session_restore_container precedent); the attribute read STILL
/// happens (the parseInt line precedes the throw — probe C4).
/// QUIRKS (recorded, NOT fixed): the flag is set even when the
/// workspace is not found (probe C2); the parse seam receives null
/// as-is (probe C6); the async marker has NO await in the body —
/// fully synchronous, host-side concern. Probe b220_probe.js P2
/// (C1-C9).
pub fn context_change_container_tab(
    workspace_id: &str,
    workspaces: &mut [Workspace],
    get_attribute: impl Fn(&str) -> Option<String>,
    parse_int: impl Fn(Option<&str>) -> Option<i64>,
    set_organizing_strip: impl FnOnce(),
    assign_container_tab_id: impl Fn(&mut Workspace, Option<i64>),
    save_workspace_leg: impl FnOnce(&Workspace),
) {
    // JS :3254 — this._organizingWorkspaceStrip = true; — FIRST,
    // unconditional (the private-field write leg; probe C1/C2).
    set_organizing_strip();
    // JS :3256-3259 — workspaces.find(w => w.uuid === (resolved id));
    // the `===` is STRICT; the `||` collapse is host-side (probe C3).
    let found = workspaces
        .iter()
        .position(|workspace| workspace.uuid == workspace_id);
    // JS :3260-3262 — parseInt(event.target.getAttribute(...)) —
    // RUNS BEFORE the throw leg (the JS line order — probe C4);
    // the attribute name is VERBATIM (probe C5).
    let user_context_id = parse_int(get_attribute("data-usercontextid").as_deref());
    if let Some(index) = found {
        // JS :3263 — workspace.containerTabId = userContextId + 0;
        // (+0 numeric no-op RECORDED; the wider number domain rides
        // on the seam — probe C7).
        assign_container_tab_id(&mut workspaces[index], user_context_id);
        // JS :3264 — this.saveWorkspace(workspace); — the ONE-
        // argument call (probe C3b).
        save_workspace_leg(&workspaces[index]);
    }
    // JS: workspace undefined -> TypeError on :3263 — the port is
    // TOTAL (no panic; the documented divergence — the assign/save
    // legs NEVER run, probe C4b/C4c).
}

/// Clean-room `#afterLoadInit()` — original
/// `src/zen/spaces/ZenSpaceManager.mjs:226-238` (Q2636 — B221,
/// the gate pair half). The post-load initialization: (1) the
/// context-menu delegate FIRST, UNCONDITIONAL (:227 — the B219 port
/// `initialize_workspace_tab_context_menus` is the host-side wiring
/// target); (2) the THREE-operand `&&` gate (:230-234 —
/// `Services.prefs.getBoolPref("zen.workspaces.swipe-actions",
/// false)` — the name and the default VERBATIM, the pref seam takes
/// (name, default) — the kbs/shortcuts.rs conflicts_enabled
/// precedent; `this.workspaceEnabled` and `!this.isPrivateWindow`
/// are host-input bools — the B308 host-state precedent); (3) under
/// the gate: the private-field write `this._swipeManager =
/// new ZenSpacesSwipe()` (:235 — the construct leg; the FFI
/// construction is host-side) THEN `this.initializeWorkspaceNavigation()`
/// (:236 — the delegate leg; ORDER: construct BEFORE navigate). The
/// :229 comment «Non UI related initializations» marks the gated
/// block. QUIRKS (recorded, NOT fixed): the menus call is
/// UNCONDITIONAL regardless of the gate (probe A8); the gate
/// short-circuits per operand (probes A2/A4/A5); the pref seam runs
/// ONCE (probe A6). Probe b221_probe.js P1 (A1-A8).
pub fn after_load_init(
    initialize_context_menus: impl FnOnce(),
    get_bool_pref: impl FnOnce(&str, bool) -> bool,
    workspace_enabled: bool,
    is_private_window: bool,
    construct_swipe_manager: impl FnOnce(),
    initialize_workspace_navigation: impl FnOnce(),
) {
    // JS :227 — this.#initializeWorkspaceTabContextMenus(); —
    // FIRST, unconditional (probe A1/A8).
    initialize_context_menus();
    // JS :230-234 — the THREE-operand `&&` gate: pref &&
    // workspaceEnabled && !isPrivateWindow (short-circuit per
    // operand — probes A2/A4/A5; the pref name + default VERBATIM —
    // probe A6).
    if get_bool_pref("zen.workspaces.swipe-actions", false)
        && workspace_enabled
        && !is_private_window
    {
        // JS :235 — this._swipeManager = new ZenSpacesSwipe(); —
        // the private-field write; the FFI construction is host-side
        // (probe A3).
        construct_swipe_manager();
        // JS :236 — this.initializeWorkspaceNavigation(); — the
        // delegate; ORDER: construct BEFORE navigate (probe A3).
        initialize_workspace_navigation();
    }
}

/// Clean-room `get shouldHaveWorkspaces()` — original
/// `src/zen/spaces/ZenSpaceManager.mjs:759-772` (Q2673 — B221,
/// the gate pair half). The cached availability predicate: (1) the
/// typeof-undefined cache gate (:760 — the cache-once; the holder
/// `&mut Option<i64>` models the private field
/// `_shouldHaveWorkspaces`, None = undefined — the save_workspace
/// &mut caller-owned precedent); (2) on a cache MISS the
/// QueryInterface chain (:761-763 — the chromeFlags FFI seam) +
/// the bitmask computation (:764-766 —
/// `chromeFlags & CHROME_TOOLBAR || chromeFlags & CHROME_MENUBAR`:
/// the `||` of TWO bitwise `&` results — the truthy `a` wins,
/// else `b`; the Ci constants are AMBIENT — the host supplies the
/// flag values, no fabrication); (3) the return (:769-770 —
/// `cached && !document.documentElement.hasAttribute("taskbartab")`:
/// the `&&` SHORT-CIRCUITS — the attribute is read ONLY when the
/// cache is truthy; the attribute name VERBATIM — the B115
/// precedent). The cached value is a NUMBER (0 or a flag value) —
/// the return FOLDS the number domain into the bool domain
/// (RECORDED — observationally identical in boolean contexts —
/// the B386 FOLDS precedent). QUIRKS (recorded, NOT fixed): the
/// cache-once (probes S2/S7); the number-domain cache (probe S3);
/// the attribute NOT read on a zero cache (probe S4); the
/// menubar-only cache=2 is TRUTHY (probe S9). Probe b221_probe.js
/// P2 (S1-S9).
pub fn should_have_workspaces(
    cached: &mut Option<i64>,
    chrome_flags_leg: impl FnOnce() -> i64,
    toolbar_flag: i64,
    menubar_flag: i64,
    has_attribute: impl FnOnce(&str) -> bool,
) -> bool {
    // JS :760 — if (typeof this._shouldHaveWorkspaces ===
    //   "undefined") { — the cache-once gate (probe S1/S2).
    if cached.is_none() {
        // JS :761-763 — window.docShell.treeOwner.QueryInterface(...).
        //   getInterface(...).chromeFlags — the FFI seam.
        let chrome_flags = chrome_flags_leg();
        // JS :764-766 — chromeFlags & CHROME_TOOLBAR ||
        //   chromeFlags & CHROME_MENUBAR — the `||` of TWO bitwise
        //   `&` results: the truthy `toolbar_hit` wins, else
        //   `menubar_hit` (probe S3; the Ci constants are
        //   host-supplied — ambient, no fabrication).
        let toolbar_hit = chrome_flags & toolbar_flag;
        let menubar_hit = chrome_flags & menubar_flag;
        *cached = Some(if toolbar_hit != 0 {
            toolbar_hit
        } else {
            menubar_hit
        });
    }
    // JS :769-770 — this._shouldHaveWorkspaces &&
    //   !document.documentElement.hasAttribute("taskbartab") — the
    //   `&&` short-circuit: the attribute is read ONLY when the
    //   cache is truthy (probe S4); the attribute name VERBATIM
    //   (probe S5); the number-domain FOLD into bool (RECORDED —
    //   probes S1/S9).
    cached.unwrap_or(0) != 0 && !has_attribute("taskbartab")
}

/// Clean-room port: the tab adoption into a space
/// (`adoptTabIntoSpace(aTab, aSpaceId = null)`,
/// `src/zen/spaces/ZenSpaceManager.mjs:1822-1839`, Q2717 — size
/// 18): the two-gate adopt-or-queue body. Gate 1 (:1823) —
/// `!this.workspaceEnabled || aTab.hasAttribute("zen-essential")`
/// with the SHORT-CIRCUIT in the port (a disabled manager never
/// reads the attribute — probe AD1). Gate 2 (:1826) —
/// `!this._workspaceCache?.length || !this.activeWorkspace`: the
/// null-cache and the empty-cache BOTH fire the queue leg (the
/// `?.length` fold — `cache_len: usize` with 0 = null-or-empty,
/// RECORDED; `active_workspace: &str` — the field initialises to
/// `""` at :63 so undefined is IMPOSSIBLE, empty = falsy, the
/// B192 lesson-4 totality precedent). The queue leg pushes the
/// VERBATIM pair `(tab, space_id)` — the settle_adopted_tabs
/// iteration type `(u64, Option<String>)` mirrors it exactly
/// (:1829; probe AD3/AD4). Then the `??` resolution (:1832) —
/// NULLISH-only: `space_id` None triggers the attribute read,
/// Some("") does NOT (probe AD5 read-count discriminator); the
/// ternary lookup (:1833) — `getWorkspaceFromId(asked)` truthy
/// keeps `asked`, falsy falls back to `active_workspace` (the leg
/// mirrors the Q2716 port domain `Option<Workspace>`, truthiness
/// = `is_some()`); the same-guard (:1834) — the attribute is
/// read a SECOND time and the equality against it returns
/// early; the write pair (:1837-1838) — `setAttribute` with the
/// VERBATIM name `"zen-workspace-id"` (the B115 precedent) and
/// the `moveTabToWorkspace(aTab, space)` delegation (the seam to
/// the Q2719 port). The attribute-read domain is `String`
/// (the DOM `getAttribute` contract — the empty string means
/// absent, so the same-guard equality stays faithful; RECORDED).
/// Both attribute names live IN the port VERBATIM.
#[allow(clippy::too_many_arguments)]
pub fn adopt_tab_into_space(
    tab: u64,
    space_id: Option<String>,
    workspace_enabled: bool,
    cache_len: usize,
    active_workspace: &str,
    tab_has_attribute: impl Fn(u64, &str) -> bool,
    push_adopted: impl FnOnce(u64, Option<String>),
    get_attribute: impl Fn(u64, &str) -> String,
    workspace_from_id: impl FnOnce(&str) -> Option<Workspace>,
    set_attribute: impl FnOnce(u64, &str, &str),
    move_tab_to_workspace: impl FnOnce(u64, &str),
) {
    // JS: if (!this.workspaceEnabled || aTab.hasAttribute("zen-essential")) {
    if !workspace_enabled || tab_has_attribute(tab, "zen-essential") {
        // JS: return;
        return;
    }
    // JS: if (!this._workspaceCache?.length || !this.activeWorkspace) {
    if cache_len == 0 || active_workspace.is_empty() {
        // JS: // A window opened for these tabs takes them in before it
        // JS: // has spaces of its own, so there is nothing to put them
        // JS: // in yet.
        // JS: this.#adoptedBeforeSpaces.push([aTab, aSpaceId]);
        push_adopted(tab, space_id);
        // JS: return;
        return;
    }
    // JS: const asked = aSpaceId ?? aTab.getAttribute("zen-workspace-id");
    // — NULLISH-only: Some("") does NOT trigger the fallback read.
    let asked = match space_id {
        Some(id) => id,
        None => get_attribute(tab, "zen-workspace-id"),
    };
    // JS: const space = this.getWorkspaceFromId(asked) ? asked : this.activeWorkspace;
    let space = if workspace_from_id(&asked).is_some() {
        asked
    } else {
        active_workspace.to_string()
    };
    // JS: if (space === aTab.getAttribute("zen-workspace-id")) {
    // — the attribute is read a SECOND time here.
    if space == get_attribute(tab, "zen-workspace-id") {
        // JS: return;
        return;
    }
    // JS: aTab.setAttribute("zen-workspace-id", space);
    set_attribute(tab, "zen-workspace-id", &space);
    // JS: this.moveTabToWorkspace(aTab, space);
    move_tab_to_workspace(tab, &space);
}

/// Clean-room port: the context-menu tab-to-workspace move
/// (`changeTabWorkspace(workspaceID)`,
/// `src/zen/spaces/ZenSpaceManager.mjs:3364-3377`, Q2774 — size
/// 14): the async move body, linear after the tabs ternary. The
/// ternary (:3365-3367) — `TabContextMenu.contextTab.multiselected`
/// picks `gBrowser.selectedTabs` (the leg) over the
/// single-element wrap `[contextTab]` (the Q2719 precedent
/// shape). The menu hide (:3368) —
/// `document.getElementById("tabContextMenu")` with the VERBATIM
/// name living IN the port (the B115/welcome_ops precedent); the
/// element leg returns `Option<u64>` and a missing element SKIPS
/// the hide while the move still runs — the original would throw
/// on the null deref; the port stays TOTAL (the B220/B192
/// totality precedent; the host contract guarantees the element
/// presence; RECORDED). The move (:3369) —
/// `moveTabsToWorkspace(tabs, workspaceID)` with the leg mirroring
/// the Q2719 inner-leg signature `(&[u64], &str)`. The
/// last-selected record (:3370-3372, the
/// `// Make sure we select the last tab in the new workspace`
/// comment) — AFTER the move (the order is a probe CT5 witness):
/// `tabs[tabs.length - 1]` on an EMPTY list yields `undefined`
/// (the quirk; the port passes `None` into the glance leg — the
/// host contract expects at least one tab; RECORDED). The await
/// (:3374-3376) — the `getWorkspaces()` result arrives as the
/// host-input slice (the change_workspace `args`-slice precedent),
/// the `find` by uuid runs IN the port, and the result (possibly
/// `None` — the not-found case passes through, probe CT7) goes
/// to the `change_workspace` leg mirroring the Q2720 port's first
/// parameter domain `Option<Workspace>`; the await itself is
/// unobservable (the result is unused, no code follows — the
/// synchronous leg is faithful; RECORDED).
#[allow(clippy::too_many_arguments)]
pub fn change_tab_workspace(
    workspace_id: &str,
    multiselected: bool,
    context_tab: u64,
    selected_tabs: impl FnOnce() -> Vec<u64>,
    get_element_by_id: impl FnOnce(&str) -> Option<u64>,
    hide_popup: impl FnOnce(u64),
    move_tabs_to_workspace: impl FnOnce(&[u64], &str),
    get_tab_or_glance_parent: impl FnOnce(Option<u64>) -> u64,
    record_last_selected_tab: impl FnOnce(&str, u64),
    workspaces: &[Workspace],
    change_workspace: impl FnOnce(Option<Workspace>),
) {
    // JS: const tabs = TabContextMenu.contextTab.multiselected
    // JS:   ? gBrowser.selectedTabs
    // JS:   : [TabContextMenu.contextTab];
    let tabs: Vec<u64> = if multiselected {
        selected_tabs()
    } else {
        vec![context_tab]
    };
    // JS: document.getElementById("tabContextMenu").hidePopup();
    if let Some(menu) = get_element_by_id("tabContextMenu") {
        hide_popup(menu);
    }
    // JS: this.moveTabsToWorkspace(tabs, workspaceID);
    move_tabs_to_workspace(&tabs, workspace_id);
    // JS: // Make sure we select the last tab in the new workspace
    // JS: this.lastSelectedWorkspaceTabs[workspaceID] =
    // JS:   gZenGlanceManager.getTabOrGlanceParent(tabs[tabs.length - 1]);
    let last = tabs.last().copied();
    record_last_selected_tab(workspace_id, get_tab_or_glance_parent(last));
    // JS: const workspaces = this.getWorkspaces();
    // JS: await this.changeWorkspace(
    // JS:   workspaces.find(workspace => workspace.uuid === workspaceID));
    let found = workspaces.iter().find(|w| w.uuid == workspace_id).cloned();
    change_workspace(found);
}

/// Clean-room port: the session-restore fragment flush
/// (`flushSessionRestoreFragments()`,
/// `src/zen/spaces/ZenSpaceManager.mjs:579-596`, Q2661 — size 18):
/// the guarded two-loop flush. The gate (:580-582) —
/// `!this.#sessionRestoreFragments` returns early; the field is a
/// Map (begin_session_restore_fragments creates `new Map()`), so an
/// EMPTY map is TRUTHY and passes the gate — only null/undefined
/// (pre-begin) fires it (the `Option` mirror: `None` = null,
/// `Some(empty)` = the empty map; RECORDED). The holder mirror is
/// `&mut Option<Vec<(u64, u64)>>` — the Map iteration order is the
/// insertion order (`Vec` preserves it), and the key uniqueness is
/// a host invariant (Map semantics; RECORDED). `mem::take` is the
/// exact one-step model — the gate read and the reset (:591
/// `this.#sessionRestoreFragments = null`) happen at entry rather
/// than after the loop; UNOBSERVABLE: the borrow checker prevents
/// any leg from reaching the holder during the call (the
/// settle_adopted_tabs precedent). The loop (:584-590): the anchor
/// leg mirrors the Q2663 port domain `Option<u64>` — a null anchor
/// makes `insertBefore(fragment, null)` APPEND host-side (the Q2663
/// doc); the `closest` leg takes the VERBATIM tag name
/// `"zen-workspace"` (:586 — the B115 precedent). The accumulation
/// (:583/:588) — a `Set` mirror: insertion order + dedup
/// (`Vec` + `contains`; a repeated space is checked ONCE — probe
/// F5; the order is a probe F6 witness). The second loop
/// (:592-594) — `checkPinsExistence` per UNIQUE space. The final
/// invalidation (:595) — `gBrowser.tabContainer._invalidateCachedTabs()`
/// ambient chain, unconditional on the non-gated path (leg).
pub fn flush_session_restore_fragments(
    fragments: &mut Option<Vec<(u64, u64)>>,
    session_restore_anchor: impl Fn(u64) -> Option<u64>,
    insert_before: impl Fn(u64, u64, Option<u64>),
    closest: impl Fn(u64, &str) -> Option<u64>,
    check_pins_existence: impl Fn(u64),
    invalidate_cached_tabs: impl FnOnce(),
) {
    // JS: if (!this.#sessionRestoreFragments) {
    // — mem::take: the gate read and the :591 reset in ONE step
    // (the settle_adopted_tabs precedent; unobservable — the
    // borrow checker keeps the legs away from the holder).
    let taken = std::mem::take(fragments);
    let fragments = match taken {
        // JS: the truthy map (or the empty map — TRUTHY too).
        Some(fragments) => fragments,
        // JS: return;
        None => return,
    };
    // JS: const filledSpaces = new Set();
    // — Set mirror: insertion order + dedup (probes F5/F6).
    let mut filled_spaces: Vec<u64> = Vec::new();
    // JS: for (const [container, fragment] of this.#sessionRestoreFragments) {
    for (container, fragment) in fragments {
        // JS: container.insertBefore(fragment, this.#sessionRestoreAnchor(container));
        // — the anchor None -> insertBefore APPENDS (host-side,
        // the Q2663 doc); the anchor is evaluated FIRST (the
        // argument order).
        let anchor = session_restore_anchor(container);
        insert_before(container, fragment, anchor);
        // JS: const spaceElement = container.closest("zen-workspace");
        if let Some(space_element) = closest(container, "zen-workspace") {
            // JS: if (spaceElement) {
            // JS:   filledSpaces.add(spaceElement);
            // JS: }
            if !filled_spaces.contains(&space_element) {
                filled_spaces.push(space_element);
            }
        }
    }
    // JS: this.#sessionRestoreFragments = null; — the mem::take at
    // entry already reset the holder (precedent above).
    // JS: for (const spaceElement of filledSpaces) {
    for space_element in filled_spaces {
        // JS: spaceElement.checkPinsExistence();
        check_pins_existence(space_element);
    }
    // JS: gBrowser.tabContainer._invalidateCachedTabs();
    invalidate_cached_tabs();
}

/// Clean-room port: the visible-tabs counter
/// (`visibleTabsFound()` — the const arrow inside
/// `updateShouldHideSeparator`,
/// `src/zen/spaces/ZenSpaceManager.mjs:3032-3048`, Q2760 — size
/// 17): the children scan with the accumulator. The lambda closes
/// over the `arrowScrollbox` method parameter — the port takes the
/// children as the `&[u64]` input (the tabbox_children slice
/// precedent; the wiring feeds `arrowScrollbox.children`). The
/// conjunction (:3036-3038) — THREE conditions with the
/// SHORT-CIRCUIT order preserved: the `hidden` attribute FIRST (a
/// hidden child skips the `closing` read AND the `zen-empty-tab`
/// read — probe V4), then `closing` (a closing child skips the
/// `zen-empty-tab` read — probe V5), then the `zen-empty-tab`
/// attribute; BOTH attribute names and the `count > 1` threshold
/// live IN the port VERBATIM (:3041 — a single visible child does
/// NOT trigger: count 1 is not > 1 — probe V2). The early return
/// (:3043 — the `// Early return` comment) fires at the SECOND
/// visible child; the remaining children are NOT read (probe V3/V8
/// read-count witnesses). The `children` slice is a snapshot fed
/// by the host (the live collection read happens at wiring time;
/// RECORDED).
pub fn visible_tabs_found(
    children: &[u64],
    has_attribute: impl Fn(u64, &str) -> bool,
    is_closing: impl Fn(u64) -> bool,
) -> bool {
    // JS: let count = 0;
    let mut count = 0u32;
    // JS: for (const child of arrowScrollbox.children) {
    for &child in children {
        // JS: if (!child.hasAttribute("hidden") && !child.closing
        // JS:   && !child.hasAttribute("zen-empty-tab")) {
        if !has_attribute(child, "hidden")
            && !is_closing(child)
            && !has_attribute(child, "zen-empty-tab")
        {
            // JS: count++;
            count += 1;
            // JS: if (count > 1) {
            if count > 1 {
                // JS: // Early return
                // JS: return true;
                return true;
            }
        }
    }
    // JS: return false;
    false
}

/// Clean-room port: the padding-top updater (`#updatePaddingTopOnTabs()`,
/// `src/zen/spaces/ZenSpaceManager.mjs:2133-2155`, Q2734 — size 19):
/// the leading `#` dropped (B171). The gate (:2138-2145) —
/// `workspaceElement && !(this.#inChangingWorkspace && !forAnimation
/// && !this._alwaysAnimatePaddingTop)`: the element truthiness is the
/// OUTER check (`Option` mirror — None = undefined; the read order is
/// preserved: the element FIRST, the conjunction after); the inner
/// conjunction keeps the VERBATIM expression shape (the
/// delete_workspace_owned_tabs :1470 precedent — a De Morgan rewrite
/// would be read-order-equivalent but changes the shape). The
/// `forAnimation` default false (:2136) — the JS default parameter
/// fires on BOTH a MISSING and an undefined argument (the host applies
/// it at call time; the port takes `bool` — RECORDED; the default and
/// undefined are BEHAVIOURALLY EQUIVALENT here — both falsy). The
/// field `_alwaysAnimatePaddingTop` (assigned `true` at :2585; read at
/// :2143; `delete`d at :2146) mirrors as `&mut Option<bool>` (None =
/// undefined/deleted; the truthy read is `is_some_and`). The `delete`
/// (:2146) — `*holder = None` (the settle-holder precedent). The
/// height (:2147-2150) — `Math.max(2, window.windowUtils
/// .getBoundsWithoutFlushing(essentialContainer).height)`: the bounds
/// leg returns the height (f64 — the JS number domain), the literal 2
/// is VERBATIM (the f64 coercion 2 -> 2.0 — RECORDED). The rAF
/// (:2151-2153) — the schedule leg receives the callback; the
/// callback body lives IN the port: the style write with the
/// VERBATIM property «paddingTop» + the VERBATIM «px» suffix
/// (`essentialsHeight + "px"` — the number-to-string concatenation is
/// `format!`). The callback is DEFERRED (the host runs it on the next
/// frame — probe U10 witness). The field read order (probe U8/U9):
/// the field is read ONLY when the first two conjuncts pass.
// The rAF leg takes the port-built callback as
// `Box<dyn FnOnce() + 'static>` — the folders_ops.rs:87 precedent
// (nested `impl Trait` in a parameter is E0666; the named-generic
// form fails inference E0308 — the Box form is the house shape).
// The 8-argument fan-out — the B090 / family `too_many_arguments`
// allow precedent (x7 in the family).
#[allow(clippy::too_many_arguments)]
#[allow(clippy::collapsible_if)]
pub fn update_padding_top_on_tabs(
    workspace_element: Option<u64>,
    in_changing_workspace: bool,
    for_animation: bool,
    always_animate_padding_top: &mut Option<bool>,
    essential_container: u64,
    get_bounds_height: impl Fn(u64) -> f64,
    schedule_frame: impl FnOnce(Box<dyn FnOnce() + 'static>),
    set_style_property: impl Fn(u64, &str, &str) + 'static,
) {
    // JS: if (workspaceElement &&
    //   !(this.#inChangingWorkspace && !forAnimation
    //     && !this._alwaysAnimatePaddingTop)) {
    // — the element truthiness is the outer check (the read order is
    // preserved: the element first, the conjunction after); the
    // conjunction shape stays VERBATIM (the :1470 precedent).
    if let Some(workspace_element) = workspace_element {
        if !(in_changing_workspace
            && !for_animation
            && !always_animate_padding_top.as_ref().is_some_and(|v| *v))
        {
            // JS: delete this._alwaysAnimatePaddingTop;
            // — the settle-holder precedent (None = undefined).
            *always_animate_padding_top = None;
            // JS: const essentialsHeight = Math.max(
            //   2, window.windowUtils.getBoundsWithoutFlushing
            //     (essentialContainer).height);
            // — the literal 2 VERBATIM (f64 domain: 2.0).
            let essentials_height = get_bounds_height(essential_container).max(2.0);
            // JS: requestAnimationFrame(() => {
            //   workspaceElement.style.paddingTop =
            //     essentialsHeight + "px";
            // });
            // — the callback body lives IN the port; the host runs
            // it on the next frame (probe U10).
            schedule_frame(Box::new(move || {
                // JS: workspaceElement.style.paddingTop =
                //   essentialsHeight + "px";
                set_style_property(
                    workspace_element,
                    "paddingTop",
                    &format!("{essentials_height}px"),
                );
            }));
        }
    }
}

/// Clean-room port: the workspace removal (`removeWorkspace(windowID)`,
/// `src/zen/spaces/ZenSpaceManager.mjs:1502-1521`, Q2700 — size 20):
/// `Promise.withResolvers()` (:1503) + the returned promise are
/// HOST-SIDE (the change_workspace :2634 precedent — the sequential
/// chain convention): the host constructs the resolvers, keeps the
/// promise side (the SOLE caller :3310 IGNORES the return value —
/// fire-and-forget, RECORDED) and passes the `resolve` handle to the
/// port. The order (:1503-1520): (1) the delete leg mirrors the
/// Q2713 DONE port `delete_workspace_owned_tabs` (:1485 — the
/// in-family consumer); (2) `getWorkspaces()` + the inline filter
/// (:1506-1510) — the port mirrors it internally: STRICT `!==` on
/// `uuid` (case-sensitive; the original cache is NOT mutated — the
/// filter returns a new list); (3) the listener leg (:1511-1517) —
/// the VERBATIM event name «ZenWorkspacesUIUpdate» + the VERBATIM
/// `{ once: true }` option; the original wrapper `() => { resolve(); }`
/// rides the resolve handle DIRECTLY (the stylistic-redundancy
/// simplification — RECORDED in the body comment; observationally
/// identical); (4) the propagate leg mirrors the Q2706 DONE
/// port `propagate_workspace_data` (:3509) with the FILTERED data (the
/// explicit argument — NOT the `??` fallback path); (5) the invalidate
/// leg (:1519) — `gBrowser.tabContainer._invalidateCachedVisibleTabs()`
/// ambient chain, FINAL. The port returns `()` — the promise return is
/// host-owned (RECORDED). Probe b224_probe.js P2.
// The listener leg takes the port-built wrapper callback as
// `Box<dyn FnOnce() + 'static>` — the folders_ops.rs:87 precedent
// (the update_padding_top_on_tabs sibling above).
pub fn remove_workspace(
    window_id: &str,
    workspaces: &[Workspace],
    resolve: impl FnOnce() + 'static,
    delete_owned_tabs: impl FnOnce(&str),
    add_event_listener: impl FnOnce(&str, Box<dyn FnOnce() + 'static>, bool),
    propagate_data: impl FnOnce(&[Workspace]),
    invalidate_cached_visible_tabs: impl FnOnce(),
) {
    // JS: let { promise, resolve } = Promise.withResolvers();
    // — HOST-SIDE (the :2634 precedent): the host keeps the promise
    // side; the resolve handle arrives as a leg.
    // JS: this.#deleteWorkspaceOwnedTabs(windowID);
    delete_owned_tabs(window_id);
    // JS: let workspacesData = this.getWorkspaces();
    // JS: workspacesData = workspacesData.filter(
    //   workspace => workspace.uuid !== windowID);
    // — STRICT !== (case-sensitive); the original array is NOT
    // mutated (the filter copies).
    let workspaces_data: Vec<Workspace> = workspaces
        .iter()
        .filter(|w| w.uuid != window_id)
        .cloned()
        .collect();
    // JS: window.addEventListener("ZenWorkspacesUIUpdate",
    //   () => { resolve(); }, { once: true });
    // — the name + the option VERBATIM. The original wrapper
    // `() => { resolve(); }` rides the resolve handle DIRECTLY — the
    // wrapper is a stylistic redundancy (clippy redundant_closure);
    // the observable contract is identical: the listener fires ->
    // resolve called once (probe R4 witness).
    add_event_listener("ZenWorkspacesUIUpdate", Box::new(resolve), true);
    // JS: this.#propagateWorkspaceData(workspacesData);
    propagate_data(&workspaces_data);
    // JS: gBrowser.tabContainer._invalidateCachedVisibleTabs();
    invalidate_cached_visible_tabs();
    // JS: return promise; — HOST-SIDE (the port returns (); the
    // promise handle is host-owned; the caller :3310 ignores it).
}

/// Clean-room port: the workspace-change engine — the orchestration
/// skeleton behind `changeWorkspace` (`#performWorkspaceChange`,
/// `src/zen/spaces/ZenSpaceManager.mjs:2018-2074`, Q2730 — size 54,
/// complex tier; the B272 engine pair with the Q2748 selection
/// function — the DIRECT call-edge :2057). The original is async and
/// reads five ambient sources (the active-workspace cache, the
/// workspace list, the folder popup timer, the pinned-tab containers,
/// the tab-container cache); the port takes every host-side value as
/// a parameter and every DOM/state write as a seam (the
/// manager_getters convention — the `change_tab_workspace`
/// precedent). The `await`s are host-side (the sync-port convention
/// B224/B228): the selection (:2057-2061) and the state update
/// (:2070-2073) ride as seams mirroring the call shapes; the caller
/// rejects on the seam error (the `change_workspace` perform-seam
/// precedent — the SAME seam shape this port fills). QUIRKS
/// (recorded NOT fixed):
/// - the options destructure takes ONLY the first variadic element
///   (`{ onInit = false, alwaysChange = false, whileScrolling =
///   false } = {}` over `...args` — the B404 CW6 quirk); the port
///   takes the three flags directly;
/// - the `previousWorkspace &&` guard leg (:2026) is TOTALITY: the
///   port requires the previous workspace — the JS undefined case
///   THROWS at :2060 (the host contract; the B220/B192 precedent);
/// - the pinned legs (:2045-2048) read the manager value ONCE in
///   the port (the original reads `this.pinnedTabsContainer` twice —
///   stable ambient); the `||` fallback logic STAYS IN the port (the
///   two ambient legs fall back INDEPENDENTLY — probe T6);
/// - the DOUBLE `_invalidateCachedTabs` (:2050 + :2056) is the
///   original's race-condition workaround (the comment :2042-2043)
///   — both calls kept;
/// - `findIndex` (-1 on miss) -> `Option<usize>` (None = -1);
/// - the tabs and the pinned containers ride as opaque u64 handles
///   (the Q2724 convention).
#[allow(clippy::too_many_arguments)]
pub fn perform_workspace_change(
    workspace: &Workspace,
    on_init: bool,
    always_change: bool,
    while_scrolling: bool,
    previous_workspace: &Workspace,
    workspaces: &[Workspace],
    this_pinned_tabs_container: Option<u64>,
    gbrowser_pinned_tabs_container: Option<u64>,
    tabcontainer_pinned_tabs_container: Option<u64>,
    set_active_workspace: impl FnOnce(&str),
    cancel_swipe_animation: impl FnOnce(),
    cancel_popup_timer: impl FnOnce(),
    mut set_container_active: impl FnMut(&str, bool),
    make_sure_empty_tab_is_first: impl FnOnce(),
    set_gbrowser_pinned_tabs_container: impl FnOnce(Option<u64>),
    set_tabcontainer_pinned_tabs_container: impl FnOnce(Option<u64>),
    mut invalidate_cached_tabs: impl FnMut(),
    organize_workspace_strip_locations: impl FnOnce(&Workspace),
    handle_tab_selection: impl FnOnce(&Workspace, bool, &str) -> Option<u64>,
    tab_linked_browser: impl FnOnce(u64) -> bool,
    warmup_tab: impl FnOnce(u64),
    update_workspace_state: impl FnOnce(&Workspace, bool, Option<u64>, Option<usize>, &Workspace),
) {
    // JS: alwaysChange = alwaysChange || onInit; (:2023 — the fold
    // BEFORE the guard: the onInit leg forces the full run).
    let always_change = always_change || on_init;
    // JS: this.activeWorkspace = workspace.uuid; (:2024 — BEFORE the
    // guard: the write happens even on the early-return leg).
    set_active_workspace(&workspace.uuid);
    // JS :2025-2032 — the early-return leg: the same workspace
    // without alwaysChange cancels the swipe animation and stops
    // (the `previousWorkspace &&` totality leg — see the doc).
    if previous_workspace.uuid == workspace.uuid && !always_change {
        // JS: this._cancelSwipeAnimation(); (:2030)
        cancel_swipe_animation();
        return;
    }
    // JS: gZenFolders.cancelPopupTimer(); (:2035)
    cancel_popup_timer();
    // JS :2038-2041 — refresh the tab cache: the container-active
    // loop (the host resolves the workspace element and writes
    // .active — the DOM-write seam).
    for other_workspace in workspaces {
        let active = other_workspace.uuid == workspace.uuid;
        set_container_active(&other_workspace.uuid, active);
    }
    // JS: this.makeSureEmptyTabIsFirst(); (:2044 — the race note
    // :2042-2043 motivates the DOUBLE invalidate below).
    make_sure_empty_tab_is_first();
    // JS :2045-2048 — the pinned || fallback legs (the two ambient
    // legs fall back INDEPENDENTLY; the manager value read ONCE).
    set_gbrowser_pinned_tabs_container(
        this_pinned_tabs_container.or(gbrowser_pinned_tabs_container),
    );
    set_tabcontainer_pinned_tabs_container(
        this_pinned_tabs_container.or(tabcontainer_pinned_tabs_container),
    );
    // JS: this.tabContainer._invalidateCachedTabs(); (:2050 — 1st)
    invalidate_cached_tabs();
    // JS :2051-2053 — the whileScrolling gate.
    if !while_scrolling {
        organize_workspace_strip_locations(previous_workspace);
    }
    // JS: this.tabContainer._invalidateCachedTabs(); (:2056 — 2nd,
    // the race pass — the comment :2055).
    invalidate_cached_tabs();
    // JS :2057-2061 — const tabToSelect = await
    // this._handleTabSelection(workspace, onInit,
    // previousWorkspace.uuid); — the await is host-side; the seam
    // mirrors the call shape (the Q2748 port below).
    let tab_to_select = handle_tab_selection(workspace, on_init, &previous_workspace.uuid);
    // JS :2062-2064 — the warmup leg (the ?. optional chaining +
    // the falsy gate: a null selection or a missing linkedBrowser
    // skips the warmup).
    if let Some(tab) = tab_to_select {
        if tab_linked_browser(tab) {
            warmup_tab(tab);
        }
    }
    // JS :2067-2069 — const previousWorkspaceIndex =
    // workspaces.findIndex(w => w.uuid === previousWorkspace.uuid);
    // — the -1 leg models as None.
    let previous_workspace_index = workspaces
        .iter()
        .position(|w| w.uuid == previous_workspace.uuid);
    // JS :2070-2073 — await this.#updateWorkspaceState(workspace,
    // onInit, tabToSelect, { previousWorkspaceIndex,
    // previousWorkspace }); — the await is host-side; the seam
    // mirrors the call shape.
    update_workspace_state(
        workspace,
        on_init,
        tab_to_select,
        previous_workspace_index,
        previous_workspace,
    );
}

/// Clean-room port: the tab-selection engine (`_handleTabSelection`,
/// `src/zen/spaces/ZenSpaceManager.mjs:2676-2728`, Q2748 — size 53,
/// complex tier; the B272 engine pair with the Q2730 orchestration —
/// the DIRECT call-edge :2057). The leading underscore is KEPT (the
/// manager_getters house naming — the `_should_change_to_tab`
/// precedent; the audit canonical_name trims it — the Q2747
/// canonical-name-match precedent). The original is async and reads
/// two ambient sources (gBrowser.selectedTab, the
/// lastSelectedWorkspaceTabs cache); the port takes the reads as
/// values and the writes as seams (the `change_tab_workspace`
/// precedent — the SAME getTabOrGlanceParent / record seam shapes).
/// The await is host-side (the sync-port convention B224/B228).
/// QUIRKS (recorded NOT fixed):
/// - the `containerTabId?.toString()` STRING leg (:2681) STAYS IN
///   the port (observable: 0 -> "0" — a truthy STRING from a falsy
///   NUMBER; the ?. skips the undefined/null leg);
/// - the `!tabToSelect` condition at :2702 is DEAD: the else branch
///   runs only when the first leg set nothing, so the condition is
///   ALWAYS true there — kept, not fixed;
/// - `gBrowser.visibleTabs` is read 3x in the original (:2709 find +
///   :2710 length + :2711 index); the port reads ONCE via the seam
///   (stable ambient);
/// - the stale comment at :2714 ("Never select an essential tab")
///   names the WRONG gate — the code calls `_shouldChangeToTab`
///   (pending/closing; the essential check lives in `_shouldShowTab`
///   :2629) — recorded, not fixed;
/// - the `previousWorkspaceId` falsy leg: the JS "" / undefined /
///   null all skip the record (:2685); the port models "" via
///   `is_empty` (the host contract: the Q2730 caller passes
///   `previousWorkspace.uuid` — never undefined);
/// - the tabs ride as opaque u64 handles (the Q2724 convention);
///   `containerTabId` rides as Option<i64> (the carrier usize CANNOT
///   express the undefined leg — the Q2747 precedent).
#[allow(clippy::too_many_arguments)]
pub fn _handle_tab_selection(
    workspace_uuid: &str,
    container_tab_id: Option<i64>,
    on_init: bool,
    previous_workspace_id: &str,
    current_selected_tab: Option<u64>,
    last_selected_tab: Option<u64>,
    workspaces: &[Workspace],
    visible_tabs: impl FnOnce() -> Vec<u64>,
    tab_pinned: impl Fn(u64) -> bool,
    tab_closing: impl FnOnce(u64) -> bool,
    should_show_tab: impl FnOnce(u64, &str, Option<&str>, &[Workspace]) -> bool,
    empty_tab: Option<u64>,
    should_change_to_tab: impl FnOnce(u64) -> bool,
    get_tab_or_glance_parent: impl FnOnce(Option<u64>) -> u64,
    record_last_selected_tab: impl FnOnce(&str, u64),
    set_visually_selected: impl FnOnce(u64),
    set_selected: impl FnOnce(u64, bool),
) -> Option<u64> {
    // JS: const oldWorkspaceId = previousWorkspaceId; (:2678)
    let old_workspace_id = previous_workspace_id;
    // JS: const containerId = workspace.containerTabId?.toString();
    // (:2681 — the STRING leg stays IN the port; the ?. skips the
    // undefined/null leg).
    let container_id: Option<String> = container_tab_id.map(|id| id.to_string());
    // JS :2685-2688 — save the current tab as last-selected for the
    // OLD workspace when its id differs (the JS falsy "" / undefined
    // / null skips the leg — the port models "" via is_empty).
    if !old_workspace_id.is_empty() && old_workspace_id != workspace_uuid {
        // JS: gZenGlanceManager.getTabOrGlanceParent(currentSelectedTab);
        let parent = get_tab_or_glance_parent(current_selected_tab);
        record_last_selected_tab(old_workspace_id, parent);
    }
    // JS :2690 — let tabToSelect = null;
    let mut tab_to_select: Option<u64> = None;
    // JS :2692-2701 — try the last-selected tab when it is visible
    // (the falsy lastSelectedTab short-circuits the _shouldShowTab
    // call — the match models it).
    let show_leg = match last_selected_tab {
        Some(last) => should_show_tab(last, workspace_uuid, container_id.as_deref(), workspaces),
        None => false,
    };
    if show_leg {
        tab_to_select = last_selected_tab;
    } else if !on_init {
        // JS :2702-2705 — the DEAD-condition leg (the !tabToSelect
        // at :2702 is ALWAYS true in the else branch — recorded NOT
        // fixed); the empty tab may itself be null (the host handle
        // — the Q2724 convention).
        tab_to_select = empty_tab;
    }
    // JS :2708-2717 — find the first suitable tab.
    let needs_find = match tab_to_select {
        Some(tab) => tab_closing(tab),
        None => true,
    };
    if needs_find {
        // JS :2709 — QUIRK: the original reads gBrowser.visibleTabs
        // 3x; the port reads ONCE (stable ambient — recorded).
        let visible = visible_tabs();
        // JS: tabToSelect = gBrowser.visibleTabs.find(tab =>
        // !tab.pinned); — the find yields undefined on miss.
        tab_to_select = visible.iter().copied().find(|t| !tab_pinned(*t));
        // JS :2710-2711 — the last-element fallback when the list
        // is non-empty.
        if tab_to_select.is_none() && !visible.is_empty() {
            tab_to_select = visible.last().copied();
        }
        // JS :2713-2716 — the _shouldChangeToTab gate; the
        // !tabToSelect short-circuit SKIPS the call on the null leg
        // (the stale :2714 comment — recorded).
        if let Some(tab) = tab_to_select {
            if !should_change_to_tab(tab) {
                tab_to_select = None;
            }
        }
    }
    // JS :2719-2721 — mark the tab visually selected (NOT on init).
    if let Some(tab) = tab_to_select {
        if !on_init {
            set_visually_selected(tab);
        }
    }
    // JS :2724-2726 — always unselect the tab from the OLD
    // workspace (the falsy currentSelectedTab skips the write).
    if let Some(current) = current_selected_tab {
        if Some(current) != tab_to_select {
            set_selected(current, false);
        }
    }
    // JS: return tabToSelect; (:2727)
    tab_to_select
}
