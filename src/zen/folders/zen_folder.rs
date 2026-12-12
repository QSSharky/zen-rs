// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

use super::folders_manager::ZenFoldersManager;

/// Pure `ZenFolder` facts for `activeGroups`; no DOM/`gBrowser`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderGroup {
    pub has_active: bool,
    pub parent: Option<usize>,
}

impl FolderGroup {
    #[must_use]
    pub const fn new(has_active: bool, parent: Option<usize>) -> Self {
        Self { has_active, parent }
    }
}

/// Clean-room `get activeGroups()`.
///
/// Original `ZenFolder.mjs`: start `currentGroup=this`; push if `hasAttribute("has-active")`;
/// while `currentGroup.group`, push active ancestors. `group` uses `gBrowser.isTabGroup(parent.parent)`;
/// here `parent` is `Option<usize>`, no DOM. Returns indices, self first. Safe cycle + bounds; no no-op.
#[must_use]
pub fn active_groups(groups: &[FolderGroup], current_index: usize) -> Vec<usize> {
    let mut active = Vec::new();
    let mut current = Some(current_index);
    let mut visited = std::collections::HashSet::new();
    while let Some(index) = current {
        if !visited.insert(index) {
            break;
        }
        let Some(group) = groups.get(index) else {
            break;
        };
        if group.has_active {
            active.push(index);
        }
        current = group.parent;
    }
    active
}

/// Clean-room `get activeSpaceFolders()`.
///
/// Original `ZenFolders.mjs`: empty if `!#foldersEnabled`;
/// `root=activeWorkspaceElement ?? gBrowser.tabContainer`; `Array.from(root.querySelectorAll("zen-folder"))`, DOM order.
/// No DOM/`querySelectorAll`; `root_zen_folders` is already query results in order. `foldersEnabled=false` => empty.
#[must_use]
pub fn active_space_folders<T>(folders_enabled: bool, root_zen_folders: &[T]) -> &[T] {
    if folders_enabled {
        root_zen_folders
    } else {
        &[]
    }
}

/// Pure `ZenFolder` `_activeTabs`; no DOM `folder-active`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ActiveTabsFolder {
    pub active_tabs: Vec<String>,
}

impl ActiveTabsFolder {
    #[must_use]
    pub fn new(active_tabs: Vec<String>) -> Self {
        Self { active_tabs }
    }
}

/// Clean-room `get activeTabs()`.
///
/// Original `ZenFolder.mjs` `_activeTabs`, `set activeTabs`, `folder-active`, `activeGroups`; here returns `_activeTabs`.
/// No DOM, no `set activeTabs`, no `folder-active`, no `group`/`activeGroups`, no unknown kind.
#[must_use]
pub fn active_tabs(folder: &ActiveTabsFolder) -> &[String] {
    folder.active_tabs.as_slice()
}

/// Opaque handle for a `ZenFolder` instance — the receiver of the
/// `isZenFolder` getter.
///
/// The `identity` tag stands for JS reference identity of the instance; no
/// receiver member is read or modeled at this position (the getter body
/// reads none). Model-level carrier: the tag is not an original member —
/// recorded (B013 `GlanceNode` precedent).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ZenFolderHandle {
    /// Model-level identity tag for the instance's reference identity
    /// (not an observed member; recorded).
    pub identity: u64,
}

/// Clean-room `get isZenFolder()`.
///
/// Original `ZenFolder.mjs:110-112`: `get isZenFolder() { return true; }`
/// — a constant getter on `nsZenFolder` (class `:11`, extends
/// `MozTabbrowserTabGroup`): every instance answers `true`; no receiver
/// member is read, so the handle carrier models the instance domain only
/// and the body is the constant. Consumers read it by truthiness
/// (`el?.isZenFolder`, `!folder?.isZenFolder` —
/// `ZenSpacesSyncApplier.sys.mjs:228/:445`) and a patch site compares
/// `=== true` (`SessionStore-sys-mjs.patch:250`); the value domain pins to
/// boolean `true`. No DOM, no `gBrowser`, no unknown kind.
#[must_use]
pub fn is_zen_folder(_folder: &ZenFolderHandle) -> bool {
    true
}

/// Clean-room `get #folderAnimationDuration()`.
///
/// Original `ZenFolders.mjs:1710-1712`: `return this._dontAnimateFolder ? 0
/// : 0.18;` — a private `#` getter on `nsZenFolders` (class `:38`), but the
/// queue records it as a position; modeled as a free function.
/// `_dontAnimateFolder` has no assignment site in `src/` (recorded: the
/// producer side is unobserved — the field is `undefined` there, hence
/// falsy); the truthiness is injected as the computed `bool` — the carrier
/// folds `undefined`/`null`/falsy into one side (B013 fold precedent).
/// The decimal literal `0.18` is the nearest f64, identical to the JS
/// `Number` parse (both correctly rounded). Consumers: `:1782`, `:2000`,
/// `:2063`, `:2088`, `:2214`, `:2274`, `:2315`, `:2349` (animation
/// options) — separate positions. No DOM, no unknown kind.
#[must_use]
pub fn folder_animation_duration(dont_animate_folder: bool) -> f64 {
    if dont_animate_folder {
        0.0
    } else {
        0.18
    }
}

/// Clean-room `get #folderRevealDuration()`.
///
/// Original `ZenFolders.mjs:1714-1716`: `return this._dontAnimateFolder ? 0
/// : 0.2;` — a private `#` getter on `nsZenFolders`, queue position;
/// modeled as a free function. Same `_dontAnimateFolder` injection model
/// as `folder_animation_duration` (no assignment site in `src/` —
/// recorded). The decimal literal `0.2` is the nearest f64, identical to
/// the JS `Number` parse. Consumer: `:2303` (reveal animation options) —
/// a separate position. No DOM, no unknown kind.
#[must_use]
pub fn folder_reveal_duration(dont_animate_folder: bool) -> f64 {
    if dont_animate_folder {
        0.0
    } else {
        0.2
    }
}

/// Carrier for a folder DOM element with the observed `parentElement` and
/// `tagName` members (the `group` getter receiver chain, the `icon`
/// getter, and the `childActiveGroups` receiver branch).
///
/// The `identity` tag stands for JS reference identity of the element —
/// model-level carrier, not an original member (recorded; B013 `GlanceNode`
/// precedent). The `tag_name` member models the observed DOM member
/// `tagName` (the strict comparison literal `"zen-workspace-collapsible-pins"`
/// at `ZenFolder.mjs:130`; the same member domain is observed in the patch
/// side — `tabgroup-mjs.patch:108` and `ZenWindowSync.sys.mjs:1682` compare
/// `tagName` against the same literal, and `Tabbrowser-sys-mjs.patch:1038`
/// against `"tab-group"`/`"zen-folder"`). The `parent_element` member models
/// the observed DOM member `parentElement` (`HTMLElement`, nullable — the
/// `?.` guard at the first level); each level is an element of the same DOM
/// domain, so the carrier is recursive. The receiver class is `nsZenFolder`
/// (`ZenFolder.mjs:11`, `export class nsZenFolder extends
/// MozTabbrowserTabGroup`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderElement {
    /// Model-level identity tag for the element's reference identity (not
    /// an observed member; recorded).
    pub identity: u64,
    /// The observed `tagName` member (the strict-comparison domain at this
    /// position; the carrier holds it verbatim — no folding observed).
    pub tag_name: String,
    /// The observed `parentElement` member (nullable; `None` folds
    /// `null`/`undefined` — recorded).
    pub parent_element: Option<Box<FolderElement>>,
}

/// `group` getter (`group`, `ZenFolder.mjs:103-108`, Q0891).
///
/// Original observation:
/// ```js
/// get group() {
///     if (gBrowser.isTabGroup(this.parentElement?.parentElement)) {
///         return this.parentElement.parentElement;
///     }
///     return null;
/// }
/// ```
/// `gBrowser` is a bare chrome global (the file has no import lines); its
/// member `isTabGroup` is the host seam — injected as the `FnOnce`
/// predicate target, never fabricated. Observed member domain (the patch
/// side, `Tabbrowser-sys-mjs.patch:1038-1042` static / `:1052-1054`
/// instance forwarder): `!!(element?.tagName == "tab-group" ||
/// element?.tagName == "zen-folder")` — `null`/`undefined` answer `false`,
/// so folding the `?.`-chain's `undefined` and the second-level `null` into
/// one `None` side is behaviorally safe at this seam (inference, recorded).
/// The second `.parentElement` access is direct (no `?.`): a `null` there
/// would make the `return` throw if `isTabGroup` answered truthy —
/// unreachable through the observed domain (recorded, not dropped). The
/// two chain reads answer the same value (no mutation between them —
/// inference, recorded). Consumers: `ZenFolders.mjs:109` (`target.group`),
/// `:111` (`target.parentElement.group`), `:354` (`group.group`),
/// `:405-407` (`tab?.group`, `group?.group`). No DOM walk beyond the
/// carrier's observed member; the queue's `no_op_risk=low`.
#[must_use]
pub fn group(
    folder: &FolderElement,
    is_tab_group: impl FnOnce(Option<&FolderElement>) -> bool,
) -> Option<FolderElement> {
    let grandparent = folder
        .parent_element
        .as_deref()
        .and_then(|parent| parent.parent_element.as_deref());
    if is_tab_group(grandparent) {
        grandparent.cloned()
    } else {
        None
    }
}

/// Opaque carrier for the element answered by the `icon` getter's
/// `querySelector(".tab-group-folder-icon")` (a folder's icon element).
///
/// The `identity` tag stands for JS reference identity of the element —
/// model-level carrier, not an original member (recorded; B013 `GlanceNode`
/// precedent). The consumers use the answer as an element (`ZenFolders.mjs:649`
/// and `:1290` — `folder.icon?.querySelector("svg .icon image")`, `:1188` —
/// `gZenEmojiPicker.open(group.icon, ...)`, `:1202` —
/// `group.icon.querySelector(...)`; `ZenFolder.mjs:77` —
/// `this.icon.appendChild(...)`, `:221` — `this.icon.querySelector("image")`),
/// so its shape is host-side DOM state; no member is read at the getter
/// position itself — recorded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FolderIcon {
    /// Model-level identity tag for the element's reference identity (not
    /// an observed member; recorded).
    pub identity: u64,
}

/// `icon` getter (`icon`, `ZenFolder.mjs:94-96`, Q0890).
///
/// Original observation: `get icon() { return
/// this.querySelector(".tab-group-folder-icon"); }` — a getter on
/// `nsZenFolder`. `querySelector` is the host seam (the element's method):
/// injected as the `FnOnce` target over the explicit receiver, never
/// fabricated; the selector literal `".tab-group-folder-icon"` is the
/// observed constant pinned in the unit. `querySelector` answers `null` on a
/// miss — folded to `None`; the null side is observed at the consumers
/// (`ZenFolders.mjs:649`/`:1290` guard with `?.` — the getter can answer
/// null/undefined). The carrier `FolderIcon` models the answered element
/// opaquely (no member is read at this position — recorded). Queue note:
/// `no_op_risk=medium` — the receiver selection (the folder, not an
/// arbitrary element) and the selector literal are the observable content.
#[must_use]
pub fn icon(
    folder: &FolderElement,
    query_selector: impl FnOnce(&FolderElement, &str) -> Option<FolderIcon>,
) -> Option<FolderIcon> {
    query_selector(folder, ".tab-group-folder-icon")
}

/// `childActiveGroups` getter (`childActiveGroups`,
/// `ZenFolder.mjs:129-136`, Q0894).
///
/// Original observation:
/// ```js
/// get childActiveGroups() {
///     if (this.tagName === "zen-workspace-collapsible-pins") {
///         return Array.from(
///             this.parentElement.querySelectorAll("zen-folder[has-active]")
///         );
///     }
///     return Array.from(this.querySelectorAll("zen-folder[has-active]"));
/// }
/// ```
/// The receiver branch reads the observed member `tagName` (the carrier's
/// `tag_name`; the strict-comparison literal is pinned — the same member and
/// literal are observed in the patch side, `tabgroup-mjs.patch:108` and
/// `ZenWindowSync.sys.mjs:1682`). Both branches query
/// `"zen-folder[has-active]"` (the observed selector literal, pinned); the
/// second branch's receiver is the `parentElement` member — the seam target
/// takes the receiver expression's value (`Option<&FolderElement>`), the
/// `group` unit's fold precedent. `Array.from` (NodeList → Array) folds into
/// the seam: the target answers the array. The detached-parent side: the
/// original's `this.parentElement.querySelectorAll(...)` throws (`TypeError`)
/// on a `null` parentElement under the branch tag — no observed producer
/// detaches a `zen-workspace-collapsible-pins` (`ZenSpace.mjs:302-304`
/// creates it via `createXULElement` + `prepend` — parented at creation);
/// the unit is total and the fold is visible to the target (recorded, not
/// dropped). Consumers: `ZenFolders.mjs:1850` (`group.childActiveGroups`),
/// `:1967` (`[group, ...group.childActiveGroups]` — spread of the array).
#[must_use]
pub fn child_active_groups(
    folder: &FolderElement,
    query: impl FnOnce(Option<&FolderElement>, &str) -> Vec<FolderElement>,
) -> Vec<FolderElement> {
    if folder.tag_name == "zen-workspace-collapsible-pins" {
        query(folder.parent_element.as_deref(), "zen-folder[has-active]")
    } else {
        query(Some(folder), "zen-folder[has-active]")
    }
}

/// Opaque carrier for the observed `event` parameter of `unloadAllTabs`.
///
/// Observation: `unloadAllTabs(event)` (`ZenFolder.mjs:261-263`) forwards
/// `event` without inspection to the private `#unloadAllActiveTabs` method;
/// the member set is NOT observed at this position and is not fabricated
/// (the `CommandsModeEvent` opaque-marker precedent). The `identity` tag
/// stands for the event object's JS reference identity — a model-level
/// carrier, not an original member (recorded; the `NavToolbox`/
/// `ZenFolderHandle` precedent).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FolderEvent {
    /// Model-level identity tag for the event's reference identity (not an
    /// observed member; recorded).
    pub identity: u64,
}

/// Unload all tabs of the folder (`unloadAllTabs`, `ZenFolder.mjs:261-263`,
/// Q0906).
///
/// Original observation:
/// ```js
/// unloadAllTabs(event) {
///     this.#unloadAllActiveTabs(event, /* noClose */ true);
/// }
/// ```
/// A delegation to the private `#unloadAllActiveTabs` method (`:265` —
/// `async`, its own queue position Q0907; the un-awaited fire-and-forget
/// shape is recorded, the `on_state_change` Q0785 precedent). The second
/// argument is the method's `noClose` parameter — the call site's inline
/// comment `/* noClose */ true` pins the argument's meaning; the method's
/// default (`noClose = false`) belongs to Q0907. The dispatch is injected as
/// `impl FnOnce` taking the receiver, the event, and the pinned `noClose`
/// value (the `icon`/`child_active_groups` explicit-receiver precedent). The
/// event carrier is opaque (see its doc). Observed consumers: `:282`
/// (`on_click` — the reset-button branch) and `ZenFolders.mjs:176` (the
/// `context_zenFolderUnloadAll` context-menu case). No DOM, no FFI, no
/// panic.
pub fn unload_all_tabs(
    folder: ZenFolderHandle,
    event: FolderEvent,
    unload_all_active_tabs: impl FnOnce(ZenFolderHandle, FolderEvent, bool),
) {
    unload_all_active_tabs(folder, event, true);
}

/// Clean-room `get collapsedMarginOffset()` (`ZenFolders.mjs:1820-1822`,
/// Q0955).
///
/// Original observation: `get collapsedMarginOffset() { return 4; }` — a
/// constant getter on `nsZenFolders`: no receiver member read, no
/// argument, no host state. The literal `4` is an exact small integer;
/// `i32` pins it exactly (the observed consumer domain is integer px
/// arithmetic: `:566`/`:1847`/`:1986`/`:2049` — `-(height + offset)` px
/// templates, `:1798` — `offset * (selectedTabs.length === 0 ? 1 : 0)`,
/// `:1839`/`:1998` — margin arithmetic; the members' types are host-side
/// — recorded). No seam, no carrier. No DOM, no FFI, no panic.
#[must_use]
pub fn collapsed_margin_offset() -> i32 {
    4
}

/// Clean-room `collapseAllFolders()` (`ZenFolders.mjs:2396-2398`, Q0967).
///
/// Original observation (the doc comment `:2394-2395`: "Collapses every
/// folder of the active space."):
/// ```js
/// async collapseAllFolders() {
///     await this.#setAllFoldersCollapsed(true);
/// }
/// ```
/// A delegation to the private `#setAllFoldersCollapsed` method (`:2407` —
/// `async`, its own queue position Q0969; the target reads
/// `this.activeSpaceFolders` — Q0966 — and awaits the per-folder
/// `#animationFinished` promise; the target body is host state at this
/// seam). The call is awaited — the unit models the synchronous
/// delegation seam; the async completion is host-side (recorded — the
/// `unload_all_tabs` Q0906 precedent). The argument is pinned `true`
/// (collapse); the pair sibling `expand_all_folders` (Q0968) pins
/// `false`. The dispatch is injected as `impl FnOnce` taking the receiver
/// (the manager `this` — the `unload_all_tabs`/`icon` explicit-receiver
/// precedent; the unit reads no manager member) and the pinned value.
/// Observed consumers: `ZenUBGlobalActions.sys.mjs:80` (the urlbar global
/// action `window.gZenFolders.collapseAllFolders()`) and
/// `tests/folders/browser_folder_collapse_all.js:59`. No DOM, no FFI, no
/// panic.
pub fn collapse_all_folders(
    manager: &ZenFoldersManager,
    set_all_folders_collapsed: impl FnOnce(&ZenFoldersManager, bool),
) {
    set_all_folders_collapsed(manager, true);
}

/// Clean-room `expandAllFolders()` (`ZenFolders.mjs:2403-2405`, Q0968).
///
/// Original observation (the doc comment `:2401-2402`: "Expands every
/// folder of the active space."):
/// ```js
/// async expandAllFolders() {
///     await this.#setAllFoldersCollapsed(false);
/// }
/// ```
/// The pair sibling of `collapse_all_folders` (Q0967): the same
/// delegation to `#setAllFoldersCollapsed` (`:2407` — Q0969) with the
/// argument pinned `false` (expand). Same seam model: `impl FnOnce` over
/// the receiver and the pinned value; the awaited async completion is
/// host-side (recorded). Observed consumers:
/// `ZenUBGlobalActions.sys.mjs:90` (the urlbar global action
/// `window.gZenFolders.expandAllFolders()`) and
/// `tests/folders/browser_folder_collapse_all.js:80`. No DOM, no FFI, no
/// panic.
pub fn expand_all_folders(
    manager: &ZenFoldersManager,
    set_all_folders_collapsed: impl FnOnce(&ZenFoldersManager, bool),
) {
    set_all_folders_collapsed(manager, false);
}
