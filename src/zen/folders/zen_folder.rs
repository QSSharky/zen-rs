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

/// Clean-room `get activeGroups()`. Original `ZenFolder.mjs`: start `currentGroup=this`; push if `hasAttribute("has-active")`
/// details: FUNCTIONS.md (active_groups).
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

/// Clean-room `get activeSpaceFolders()`. Original `ZenFolders.mjs`: empty if `!foldersEnabled`
/// details: FUNCTIONS.md (active_space_folders).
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

/// Clean-room `get activeTabs()`. Original `ZenFolder.mjs` `_activeTabs`, `set activeTabs`, `folder-active`, `activeGroups`; here returns `_activeTabs`
/// details: FUNCTIONS.md (active_tabs).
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

/// Clean-room `get isZenFolder()`. Original `ZenFolder.mjs:110-112`: `get isZenFolder() { return true; }`
/// details: FUNCTIONS.md (is_zen_folder).
#[must_use]
pub fn is_zen_folder(_folder: &ZenFolderHandle) -> bool {
    true
}

/// Clean-room `get folderAnimationDuration()`. Original `ZenFolders.mjs:1710-1712`
/// details: FUNCTIONS.md (folder_animation_duration).
#[must_use]
pub fn folder_animation_duration(dont_animate_folder: bool) -> f64 {
    if dont_animate_folder {
        0.0
    } else {
        0.18
    }
}

/// Clean-room `get folderRevealDuration()`. Original `ZenFolders.mjs:1714-1716`
/// details: FUNCTIONS.md (folder_reveal_duration).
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

/// Clean-room port: `group` getter (`group`, `ZenFolder.mjs:103-108`, Q0891). Original observation
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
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

/// Clean-room port: `icon` getter (`icon`, `ZenFolder.mjs:94-96`, Q0890). Original observation
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn icon(
    folder: &FolderElement,
    query_selector: impl FnOnce(&FolderElement, &str) -> Option<FolderIcon>,
) -> Option<FolderIcon> {
    query_selector(folder, ".tab-group-folder-icon")
}

/// Clean-room port: `childActiveGroups` getter (`childActiveGroups`, `ZenFolder.mjs:129-136`, Q0894)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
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

/// Clean-room port: Unload all tabs of the folder (`unloadAllTabs`, `ZenFolder.mjs:261-263`, Q0906)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub fn unload_all_tabs(
    folder: ZenFolderHandle,
    event: FolderEvent,
    unload_all_active_tabs: impl FnOnce(ZenFolderHandle, FolderEvent, bool),
) {
    unload_all_active_tabs(folder, event, true);
}

/// Clean-room `get collapsedMarginOffset()` (`ZenFolders.mjs:1820-1822`, Q0955)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn collapsed_margin_offset() -> i32 {
    4
}

/// Clean-room `collapseAllFolders()` (`ZenFolders.mjs:2396-2398`, Q0967). Original observation (the doc comment `:2394-2395`: "Collapses every
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub fn collapse_all_folders(
    manager: &ZenFoldersManager,
    set_all_folders_collapsed: impl FnOnce(&ZenFoldersManager, bool),
) {
    set_all_folders_collapsed(manager, true);
}

/// Clean-room `expandAllFolders()` (`ZenFolders.mjs:2403-2405`, Q0968). Original observation (the doc comment `:2401-2402`: "Expands every
/// details: archive/FUNCTIONS_modules_B053.md.
pub fn expand_all_folders(
    manager: &ZenFoldersManager,
    set_all_folders_collapsed: impl FnOnce(&ZenFoldersManager, bool),
) {
    set_all_folders_collapsed(manager, false);
}
