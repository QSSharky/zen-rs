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

/// Clean-room port: `group` getter (`group`, `ZenFolder.mjs:103-108`, Q1089). Original observation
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

/// Clean-room port: `icon` getter (`icon`, `ZenFolder.mjs:94-96`, Q1088). Original observation
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn icon(
    folder: &FolderElement,
    query_selector: impl FnOnce(&FolderElement, &str) -> Option<FolderIcon>,
) -> Option<FolderIcon> {
    query_selector(folder, ".tab-group-folder-icon")
}

/// Clean-room port: `childActiveGroups` getter (`childActiveGroups`, `ZenFolder.mjs:129-136`, Q1092)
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

/// Clean-room port: Unload all tabs of the folder (`unloadAllTabs`, `ZenFolder.mjs:261-263`, Q1104)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub fn unload_all_tabs(
    folder: ZenFolderHandle,
    event: FolderEvent,
    unload_all_active_tabs: impl FnOnce(ZenFolderHandle, FolderEvent, bool),
) {
    unload_all_active_tabs(folder, event, true);
}

/// Clean-room `get collapsedMarginOffset()` (`ZenFolders.mjs:1820-1822`, Q1184)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn collapsed_margin_offset() -> i32 {
    4
}

/// Clean-room `collapseAllFolders()` (`ZenFolders.mjs:2396-2398`, Q1199). Original observation (the doc comment `:2394-2395`: "Collapses every
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub fn collapse_all_folders(
    manager: &ZenFoldersManager,
    set_all_folders_collapsed: impl FnOnce(&ZenFoldersManager, bool),
) {
    set_all_folders_collapsed(manager, true);
}

/// Clean-room `expandAllFolders()` (`ZenFolders.mjs:2403-2405`, Q1200). Original observation (the doc comment `:2401-2402`: "Expands every
/// details: archive/FUNCTIONS_modules_B053.md.
pub fn expand_all_folders(
    manager: &ZenFoldersManager,
    set_all_folders_collapsed: impl FnOnce(&ZenFoldersManager, bool),
) {
    set_all_folders_collapsed(manager, false);
}

/// Clean-room `rename()` (Q1093 — `src/zen/folders/ZenFolder.mjs:138`,
/// size 9): the folder rename — the guard
/// `document.documentElement.hasAttribute("zen-sidebar-expanded")`
/// (the VERBATIM attribute name — a missing sidebar → return,
/// ZERO further effects: the label is NOT read); then
/// `gZenTabRenamer.start({target: this.labelElement, explicit:
/// true})` — the options object as TWO seam arguments (the
/// target handle + the VERBATIM `explicit` boolean true). Probe
/// b154_probe.js P1–P2.
pub fn rename(
    has_attribute: impl FnOnce(&str) -> bool,
    get_label_element: impl FnOnce() -> u64,
    start_renamer: impl FnOnce(u64, bool),
) {
    // JS: if (!document.documentElement.hasAttribute("zen-sidebar-expanded")) {
    //       return;
    //     }
    if !has_attribute("zen-sidebar-expanded") {
        return;
    }
    // JS: gZenTabRenamer.start({
    //       target: this.labelElement,
    //       explicit: true,
    //     });
    let label = get_label_element();
    start_renamer(label, true);
}

/// Clean-room `createSubfolder()` (Q1094 —
/// `src/zen/folders/ZenFolder.mjs:148`, size 13): the subfolder
/// creation — the do-WHILE parent expansion (the body runs ONCE
/// MINIMUM: `this.collapsed = false` unconditionally; the walk
/// climbs `currentFolder.group` while it exists); then
/// `gZenFolders.createFolder([], {...})` with the VERBATIM
/// label «Subfolder», the `renameFolder: !testingEnabled`
/// INVERSION and `insertAfter: this.groupContainer.lastElementChild`.
/// Probe b154_probe.js P3–P6.
pub fn create_subfolder(
    folder: u64,
    mut set_collapsed: impl FnMut(u64, bool),
    get_group: impl Fn(u64) -> Option<u64>,
    get_testing_enabled: impl FnOnce() -> bool,
    get_last_element_child: impl FnOnce(u64) -> u64,
    create_folder: impl FnOnce(&[u64], bool, &str, u64),
) {
    // JS: let currentFolder = this;
    //     do {
    //       currentFolder.collapsed = false;
    //       currentFolder = currentFolder.group;
    //     } while (currentFolder);
    let mut current = folder;
    loop {
        set_collapsed(current, false);
        match get_group(current) {
            Some(next) => current = next,
            None => break,
        }
    }
    // JS: gZenFolders.createFolder([], {
    //       renameFolder: !gZenUIManager.testingEnabled,
    //       label: "Subfolder",
    //       insertAfter: this.groupContainer.lastElementChild,
    //     });
    create_folder(
        &[],
        !get_testing_enabled(),
        "Subfolder",
        get_last_element_child(folder),
    );
}

/// Clean-room `get allItems()` (Q1097 —
/// `src/zen/folders/ZenFolder.mjs:197`, size 9): the children
/// getter — the filter over `groupContainer.children` dropping
/// the TWO VERBATIM class names («zen-tab-group-start»,
/// «pinned-tabs-container-separator») via the `!(A || B)` form
/// (the || SHORT-CIRCUITS: the start match skips the separator
/// probe). The family triple (B154): all_items_recursive
/// ITERATES it; unpack_tabs REVERSE-iterates it. Probe
/// b154_probe.js P13–P15.
pub fn all_items(children: &[u64], class_contains: impl Fn(u64, &str) -> bool) -> Vec<u64> {
    // JS: return [...this.groupContainer.children].filter(
    //       child =>
    //         !(
    //           child.classList.contains("zen-tab-group-start") ||
    //           child.classList.contains("pinned-tabs-container-separator")
    //         )
    //     );
    children
        .iter()
        .copied()
        .filter(|child| {
            // (the JS `!(A || B)` form kept VERBATIM.)
            !(class_contains(*child, "zen-tab-group-start")
                || class_contains(*child, "pinned-tabs-container-separator"))
        })
        .collect()
}

/// Clean-room `get allItemsRecursive()` (Q1096 —
/// `src/zen/folders/ZenFolder.mjs:185`, size 11): the recursive
/// items getter — the flat walk over the sibling `all_items`
/// (the family-composition: the SAME filter); a zen-folder item
/// contributes ITSELF FIRST then its own recursive items (the
/// `items.push(item, ...item.allItemsRecursive)` order); a plain
/// item contributes itself. The recursion terminates on the
/// host-side children map (the leaves return empty). Probe
/// b154_probe.js P16–P19.
pub fn all_items_recursive<'a>(
    children: &'a [u64],
    class_contains: &'a impl Fn(u64, &str) -> bool,
    is_zen_folder: &'a impl Fn(u64) -> bool,
    get_children_of: &'a impl Fn(u64) -> Vec<u64>,
) -> Vec<u64> {
    let mut items = Vec::new();
    // JS: for (const item of this.allItems) {
    for item in all_items(children, class_contains) {
        // JS: if (item.isZenFolder) {
        //       items.push(item, ...item.allItemsRecursive);
        //     } else {
        //       items.push(item);
        //     }
        if is_zen_folder(item) {
            items.push(item);
            items.extend(all_items_recursive(
                &get_children_of(item),
                class_contains,
                is_zen_folder,
                get_children_of,
            ));
        } else {
            items.push(item);
        }
    }
    items
}

/// Clean-room `async unpackTabs()` (Q1095 —
/// `src/zen/folders/ZenFolder.mjs:162`, size 11): the tab-
/// unpacking — `this.collapsed = false` FIRST; then the
/// REVERSED iteration over the sibling `all_items` result (the
/// family-composition — `this.allItems.reverse()` mutates the
/// fresh filtered array; the reversed order is the pin); per
/// item the split-view MAPPING (`tab.group.hasAttribute("split-
/// view-group") ? tab.group : tab` — a MISSING group is the JS
/// TypeError, modeled as the MID-LOOP PREFIX: the processed
/// items stay, the offending one throws, the later items are
/// NEVER reached — the tabs_popup initTabsPopup precedent);
/// then the branch: «zen-empty-tab» → removeTab ELSE ungroupTab
/// (the VERBATIM attribute literals). 8 args — the
/// too-many-arguments precedent. Probe b154_probe.js P7–P12.
#[allow(clippy::too_many_arguments)]
pub fn unpack_tabs(
    folder: u64,
    set_collapsed: impl FnOnce(u64, bool),
    children: &[u64],
    class_contains: impl Fn(u64, &str) -> bool,
    get_tab_group: impl Fn(u64) -> Option<u64>,
    has_attribute: impl Fn(u64, &str) -> bool,
    mut remove_tab: impl FnMut(u64),
    mut ungroup_tab: impl FnMut(u64),
) {
    // JS: this.collapsed = false;
    set_collapsed(folder, false);
    // JS: for (let tab of this.allItems.reverse()) {
    let mut items = all_items(children, class_contains);
    items.reverse();
    for tab in items {
        // JS: tab = tab.group.hasAttribute("split-view-group") ? tab.group : tab;
        // (the missing group → the JS TypeError → the modeled
        // mid-loop prefix.)
        let mapped = match get_tab_group(tab) {
            Some(group) => {
                if has_attribute(group, "split-view-group") {
                    group
                } else {
                    tab
                }
            }
            None => return,
        };
        // JS: if (tab.hasAttribute("zen-empty-tab")) {
        //       gBrowser.removeTab(tab);
        //     } else {
        //       gBrowser.ungroupTab(tab);
        //     }
        if has_attribute(mapped, "zen-empty-tab") {
            remove_tab(mapped);
        } else {
            ungroup_tab(mapped);
        }
    }
}

/// Clean-room `get iconURL()` (Q1100 —
/// `src/zen/folders/ZenFolder.mjs:220`, size 3): the icon-URL
/// getter — `this.icon.querySelector("image")?.getAttribute("href")
/// || ""`: the OPTIONAL CHAINING (a missing «image» element →
/// the "" fallback, the attribute NEVER read); the attribute
/// NULL → the "" fallback; the EMPTY href → the "" fallback (the
/// JS || on the falsy ""); the «image»/«href» literals VERBATIM.
/// Probe b154_probe.js P20–P24.
pub fn icon_url(
    icon: u64,
    query_selector: impl FnOnce(u64, &str) -> Option<u64>,
    get_attribute: impl FnOnce(u64, &str) -> Option<String>,
) -> String {
    // JS: return this.icon.querySelector("image")?.getAttribute("href") || "";
    match query_selector(icon, "image") {
        Some(image) => get_attribute(image, "href").unwrap_or_default(),
        None => String::new(),
    }
}

/// Clean-room `init()` (Q1112 — `src/zen/folders/ZenFolders.mjs:56`,
/// size 11): the manager lifecycle init — the field write
/// `this.#foldersEnabled = !gZenWorkspaces.privateWindowOrDisabled`
/// happens FIRST (BEFORE the guard — the negation INVERSION: the
/// seam receives the NEGATED flag; the write is visible even on
/// the guard-fail path); the guard `!this.#foldersEnabled` →
/// return (the THREE inits ZERO); the order VERBATIM:
/// #initContextMenu → #initTabsPopup → #initEventListeners.
/// NAME COLLISION: the canonical name `init` collides with the
/// mods module's flat re-export (`src/zen/mods/mod.rs:18` —
/// `src/zen/mod.rs` globs both folders and mods) — NOT flat
/// re-exported: canonical module path only (the B089
/// `invalidate` / B109 `calculate_distance` / glance `init`
/// precedent — see the comment in `src/zen/glance/mod.rs`).
/// Probe b155_probe.js P18–P20, P23.
pub fn init(
    get_private_window_or_disabled: impl FnOnce() -> bool,
    set_folders_enabled: impl FnOnce(bool),
    init_context_menu: impl FnOnce(),
    init_tabs_popup: impl FnOnce(),
    init_event_listeners: impl FnOnce(),
) {
    // JS: this.#foldersEnabled = !gZenWorkspaces.privateWindowOrDisabled;
    let enabled = !get_private_window_or_disabled();
    set_folders_enabled(enabled);
    // JS: if (!this.#foldersEnabled) {
    //       return;
    //     }
    if !enabled {
        return;
    }
    // JS: this.#initContextMenu();
    //     this.#initTabsPopup();
    //     this.#initEventListeners();
    init_context_menu();
    init_tabs_popup();
    init_event_listeners();
}

/// Clean-room `ungroupTabsFromActiveGroups(tabs)` (Q1168 —
/// `src/zen/folders/ZenFolders.mjs:1483`, size 5): the per-tab
/// ungroup loop — `gBrowser.ungroupTabsUntilNoActive(tab)` per
/// tab IN ORDER (the literal method name travels through the
/// seam). Probe b155_probe.js P21–P22, P23–P24.
pub fn ungroup_tabs_from_active_groups(
    tabs: &[u64],
    mut ungroup_tabs_until_no_active: impl FnMut(u64),
) {
    // JS: for (const tab of tabs) {
    //       gBrowser.ungroupTabsUntilNoActive(tab);
    //     }
    for &tab in tabs {
        ungroup_tabs_until_no_active(tab);
    }
}

/// Clean-room `get resetButton()` (Q1103 —
/// `src/zen/folders/ZenFolder.mjs:254`, size 6): the reset-button
/// getter — `this.labelElement.parentElement?.querySelector(".tab-
/// reset-button") ?? null`: the OPTIONAL CHAINING on the
/// parentElement (an ABSENT parent → the querySelector NEVER
/// runs → null); the querySelector NULL → the `?? null` fallback
/// (null either way); the «.tab-reset-button» literal VERBATIM.
/// Probe b156_probe.js P1–P4, P20–P21.
pub fn reset_button(
    folder: u64,
    get_label_element: impl FnOnce(u64) -> u64,
    get_parent_element: impl FnOnce(u64) -> Option<u64>,
    query_selector: impl FnOnce(u64, &str) -> Option<u64>,
) -> Option<u64> {
    // JS: this.labelElement.parentElement?.querySelector(".tab-reset-button") ?? null
    let label = get_label_element(folder);
    match get_parent_element(label) {
        Some(parent) => query_selector(parent, ".tab-reset-button"),
        // (the ?. short-circuit: the absent parent → the
        // querySelector NEVER runs → the ?? null fallback.)
        None => None,
    }
}

/// Clean-room `async #unloadAllActiveTabs(event, noClose)` (Q1105
/// — `src/zen/folders/ZenFolder.mjs:265`, size 9): the unload
/// worker — the CLOSE-SHORTCUT await FIRST (the options object
/// as seam arguments: the noClose parameter + the VERBATIM
/// `alwaysUnload: true` INDEPENDENT of noClose + the folderToUnload
/// handle); then `this.activeTabs = []` (the EMPTY array verbatim
/// — the setter Q1101 host-composes later) + `this.collapsed =
/// true`. The receiver/event convention follows the sibling
/// `unload_all_tabs` (Q1104 — `ZenFolderHandle`/`FolderEvent`).
/// Probe b156_probe.js P5–P9, P20–P21.
pub fn unload_all_active_tabs(
    folder: ZenFolderHandle,
    event: FolderEvent,
    no_close: bool,
    get_tabs: impl FnOnce(ZenFolderHandle) -> Vec<u64>,
    close_tab_shortcut: impl FnOnce(FolderEvent, Vec<u64>, bool, bool, ZenFolderHandle),
    set_active_tabs: impl FnOnce(ZenFolderHandle, Vec<u64>),
    set_collapsed: impl FnOnce(ZenFolderHandle, bool),
) {
    // JS: await gZenPinnedTabManager.onCloseTabShortcut(event, this.tabs, {
    //       noClose, alwaysUnload: true, folderToUnload: this,
    //     });
    let tabs = get_tabs(folder);
    close_tab_shortcut(event, tabs, no_close, true, folder);
    // JS: this.activeTabs = [];
    set_active_tabs(folder, Vec::new());
    // JS: this.collapsed = true;
    set_collapsed(folder, true);
}

/// Clean-room `on_click(event)` (Q1106 —
/// `src/zen/folders/ZenFolder.mjs:275`, size 13): the click
/// dispatcher — the IDENTITY guard `event.target === this.resetButton`
/// (the resetButton SIBLING read — the host composes the Q1103
/// getter; the read is UNCONDITIONAL — even on mismatch the
/// compare needs it); the match branch: `event.stopPropagation()`
/// FIRST → the «live-folder-action» attribute branch (match →
/// `lazy.ZenLiveFoldersManager.handleEvent`; else →
/// `this.unloadAllTabs` — the Q1104 sibling via the seam) →
/// return; the mismatch branch: `super.on_click(event)` (the
/// super-seam — stopPropagation NEVER runs there). 9 args — the
/// too-many-arguments precedent. Probe b156_probe.js P10–P15,
/// P20–P21.
#[allow(clippy::too_many_arguments)]
pub fn on_click(
    folder: ZenFolderHandle,
    event: FolderEvent,
    event_target: u64,
    get_reset_button: impl FnOnce(ZenFolderHandle) -> u64,
    stop_propagation: impl FnOnce(FolderEvent),
    has_attribute: impl FnOnce(u64, &str) -> bool,
    live_folder_handle_event: impl FnOnce(FolderEvent),
    unload_all_tabs: impl FnOnce(ZenFolderHandle, FolderEvent),
    super_on_click: impl FnOnce(FolderEvent),
) {
    // JS: if (event.target === this.resetButton) {
    // (the resetButton SIBLING read — unconditional: even the
    // mismatch path compares against it.)
    let reset_button = get_reset_button(folder);
    if event_target == reset_button {
        // JS: event.stopPropagation();
        stop_propagation(event);
        // JS: if (event.target.hasAttribute("live-folder-action")) {
        //       lazy.ZenLiveFoldersManager.handleEvent(event);
        //     } else {
        //       this.unloadAllTabs(event);
        //     }
        //     return;
        if has_attribute(event_target, "live-folder-action") {
            live_folder_handle_event(event);
        } else {
            unload_all_tabs(folder, event);
        }
        return;
    }
    // JS: super.on_click(event);
    super_on_click(event);
}

/// Clean-room `get rootMostCollapsedFolder()` (Q1109 —
/// `src/zen/folders/ZenFolder.mjs:318`, size 11): the root-most-
/// collapsed walker — the do-WHILE body runs ONCE MINIMUM (the
/// receiver is always truthy); the walk climbs the `.group`
/// chain BOTTOM-UP; EVERY collapsed ancestor OVERWRITES
/// `rootMost` (the LAST write wins — the OUTERMOST collapsed
/// folder); the chain end (null) → the walk stops; none
/// collapsed → null. Termination is the host model's
/// responsibility (a cyclic chain would loop forever — exactly
/// as in the JS original). The reveal_folder consumer (B155
/// Q1197 — the loop quirk re-reads THIS getter). Probe
/// b156_probe.js P16–P19, P20–P21.
pub fn root_most_collapsed_folder(
    folder: u64,
    get_collapsed: impl Fn(u64) -> bool,
    get_group: impl Fn(u64) -> Option<u64>,
) -> Option<u64> {
    // JS: let current = this;
    //     let rootMost = null;
    let mut current = folder;
    let mut root_most = None;
    //     do {
    //       if (current.collapsed) {
    //         rootMost = current;
    //       }
    //       current = current.group;
    //     } while (current);
    loop {
        if get_collapsed(current) {
            // (EVERY collapsed ancestor overwrites — the LAST
            // write wins: the OUTERMOST collapsed folder.)
            root_most = Some(current);
        }
        match get_group(current) {
            Some(next) => current = next,
            None => break,
        }
    }
    //     return rootMost;
    root_most
}

/// Clean-room `connectedCallback()` (Q1087 —
/// `src/zen/folders/ZenFolder.mjs:69`, size 24): the lifecycle
/// hook — super FIRST + the pinned write SECOND (BOTH
/// UNCONDITIONAL — the #initialized guard comes AFTER them, so
/// even an already-initialized folder still runs both); the
/// guard: ALREADY-INITIALIZED → RETURN (the rest of the effects
/// ZERO); then `#initialized = true` written BEFORE the rest;
/// `_activeTabs = []` (the EMPTY array); the icon append
/// (`cloneNode(true)` — the DEEP flag VERBATIM); the parent
/// context attribute («context»/«zenFolderActions» literals
/// VERBATIM); the onRenameFinished ASSIGNMENT (the closure BODY
/// is host-composed — assigned, NOT called); collapsed →
/// groupContainer hidden write (the `setAttribute("hidden",
/// true)` boolean → the «true» string coercion convention, the
/// B153 precedent). NOT flat re-exported at folders level —
/// the name collides with the spaces flat re-export
/// (`src/zen/spaces/mod.rs:108`) through the zen-glob;
/// module-path access only (the B151/B155-init precedent).
/// Probe b157_probe.js C1–C11, P20–P21.
#[allow(clippy::too_many_arguments)]
pub fn connected_callback(
    folder: u64,
    super_connected_callback: impl FnOnce(u64),
    get_label_element: impl FnOnce(u64) -> u64,
    set_pinned: impl FnOnce(u64, bool),
    get_initialized: impl FnOnce(u64) -> bool,
    set_initialized: impl FnOnce(u64, bool),
    set_active_tabs: impl FnOnce(u64, Vec<u64>),
    get_icon: impl FnOnce(u64) -> u64,
    clone_raw_icon: impl FnOnce(bool) -> u64,
    append_child: impl FnOnce(u64, u64),
    get_parent_element: impl FnOnce(u64) -> Option<u64>,
    // (FnMut — the seam fires TWICE on the full path: the
    // context write, then the conditional hidden write.)
    mut set_attribute: impl FnMut(u64, &str, &str),
    set_rename_finished: impl FnOnce(u64),
    get_collapsed: impl FnOnce(u64) -> bool,
    get_group_container: impl FnOnce(u64) -> u64,
) {
    // JS: super.connectedCallback();
    super_connected_callback(folder);
    // JS: this.labelElement.pinned = true;
    let label = get_label_element(folder);
    set_pinned(label, true);
    // JS: if (this.#initialized) { return; }
    if get_initialized(folder) {
        return;
    }
    // JS: this.#initialized = true;
    set_initialized(folder, true);
    // JS: this._activeTabs = [];
    set_active_tabs(folder, Vec::new());
    // JS: this.icon.appendChild(nsZenFolder.rawIcon.cloneNode(true));
    let icon = get_icon(folder);
    let raw_icon_clone = clone_raw_icon(true);
    append_child(icon, raw_icon_clone);
    // JS: this.labelElement.parentElement.setAttribute("context", "zenFolderActions");
    if let Some(parent) = get_parent_element(label) {
        set_attribute(parent, "context", "zenFolderActions");
    }
    // JS: this.labelElement.onRenameFinished = newLabel => {...};
    // (the ASSIGNMENT — the closure BODY is host-composed:
    // trim || "Folder" + the «ZenFolderRenamed» CustomEvent
    // {bubbles: true} + dispatchEvent; here the seam only
    // ASSIGNS.)
    set_rename_finished(label);
    // JS: if (this.collapsed) {
    //       this.groupContainer.setAttribute("hidden", true);
    //     }
    if get_collapsed(folder) {
        let container = get_group_container(folder);
        // (the boolean true → the «true» string coercion, the
        // B153 precedent.)
        set_attribute(container, "hidden", "true");
    }
}

/// Clean-room `addTabs(tabs)` (Q1107 —
/// `src/zen/folders/ZenFolder.mjs:289`, size 23): the tab
/// intake — the per-tab loop with TWO INDEPENDENT ifs (the
/// «zen-essential» check FIRST → `removeEssentials(tab, false)`
/// — the false literal VERBATIM; then the `tab.group !== this`
/// check → outside — a GROUP-LESS tab (null) !== this →
/// OUTSIDE); super.addTabs AFTER the full loop (the FULL tabs);
/// then the 4-condition guard with && SHORT-CIRCUIT (collapsed
/// FIRST; `_sessionRestoring` read ONLY if collapsed;
/// `isLiveFolder` read ONLY if collapsed && !sessionRestoring;
/// the length check last) → per-outside setAttribute(«folder-
/// active», «true») IN ORDER → animateCollapse LAST. 11 args —
/// the too-many-arguments precedent. Probe b157_probe.js
/// A1–A11, P20–P21.
#[allow(clippy::too_many_arguments)]
pub fn add_tabs(
    folder: u64,
    tabs: &[u64],
    has_attribute: impl Fn(u64, &str) -> bool,
    remove_essentials: impl Fn(u64, bool),
    get_tab_group: impl Fn(u64) -> Option<u64>,
    super_add_tabs: impl Fn(&[u64]),
    get_collapsed: impl Fn(u64) -> bool,
    get_session_restoring: impl Fn() -> bool,
    get_is_live_folder: impl Fn(u64) -> bool,
    set_attribute: impl Fn(u64, &str, &str),
    animate_collapse: impl Fn(u64),
) {
    // JS: let tabsFromOutside = [];
    let mut tabs_from_outside: Vec<u64> = Vec::new();
    // JS: for (let tab of tabs) {
    for &tab in tabs {
        // JS: if (tab.hasAttribute("zen-essential")) {
        //       gZenPinnedTabManager.removeEssentials(tab, false);
        //     }
        if has_attribute(tab, "zen-essential") {
            remove_essentials(tab, false);
        }
        // JS: if (tab.group !== this) {
        //       tabsFromOutside.push(tab);
        //     }
        // (a GROUP-LESS tab (null) !== this → OUTSIDE.)
        if get_tab_group(tab) != Some(folder) {
            tabs_from_outside.push(tab);
        }
    }
    // JS: super.addTabs(tabs);
    super_add_tabs(tabs);
    // JS: if (this.collapsed && !gZenFolders._sessionRestoring &&
    //       this.isLiveFolder && tabsFromOutside.length) {
    // (&& SHORT-CIRCUIT — the chain mirrors the JS ONE-liner:
    // the session-restoring read happens ONLY when collapsed;
    // the isLiveFolder read ONLY when collapsed && !session-
    // restoring; the length check only after both passed.)
    if get_collapsed(folder)
        && !get_session_restoring()
        && get_is_live_folder(folder)
        && !tabs_from_outside.is_empty()
    {
        // JS: tabsFromOutside.forEach(tab => {
        //       tab.setAttribute("folder-active", "true");
        //     });
        for &tab in &tabs_from_outside {
            set_attribute(tab, "folder-active", "true");
        }
        // JS: gZenFolders.animateCollapse(this);
        animate_collapse(folder);
    }
}

/// Clean-room `#initEventListeners()` (Q1118 —
/// `src/zen/folders/ZenFolders.mjs:224`, size 27): the listener
/// wiring — the ELEVEN window.addEventListener calls (literals
/// VERBATIM, IN ORDER — each receives the manager handle as BOTH
/// the target context and the listener); the onNewFolder bind
/// ONCE (the SAME bound handle for BOTH context-menu elements —
/// the by-id literals «zen-context-menu-new-folder» +
/// «zen-context-menu-new-folder-toolbar» VERBATIM, the «command»
/// event VERBATIM); then the initMoveTabToFolder sibling seam
/// (Q1119 — host-composed); then SessionStore.promiseInitialized
/// .then — the callback REGISTERED now, its body (the cancel-
/// PopupTimer bind + the tabContainer dragstart registration —
/// the «dragstart» literal VERBATIM) runs ONLY when the host
/// FIRES the promise (the B150 boxed-closure convention). 10
/// args — the too-many-arguments precedent. Probe b158_probe.js
/// I1–I8, P20–P21.
#[allow(clippy::too_many_arguments)]
pub fn init_event_listeners(
    manager: u64,
    window_add_event_listener: impl Fn(u64, &str, u64),
    bind_on_new_folder: impl FnOnce(u64) -> u64,
    get_element_by_id: impl Fn(&str) -> u64,
    element_add_event_listener: impl Fn(u64, &str, u64),
    init_move_tab_to_folder: impl FnOnce(u64),
    promise_initialized_then: impl FnOnce(Box<dyn FnOnce() + 'static>),
    bind_cancel_popup_timer: impl FnOnce(u64) -> u64 + 'static,
    get_tab_container: impl FnOnce() -> u64 + 'static,
    container_add_event_listener: impl Fn(u64, &str, u64) + 'static,
) {
    // JS: window.addEventListener("TabGrouped", this);
    //     ... (ELEVEN calls — the literals VERBATIM, IN ORDER.)
    window_add_event_listener(manager, "TabGrouped", manager);
    window_add_event_listener(manager, "TabUngrouped", manager);
    window_add_event_listener(manager, "TabGroupCreate", manager);
    window_add_event_listener(manager, "TabPinned", manager);
    window_add_event_listener(manager, "TabUnpinned", manager);
    window_add_event_listener(manager, "TabGroupExpand", manager);
    window_add_event_listener(manager, "TabGroupCollapse", manager);
    window_add_event_listener(manager, "FolderGrouped", manager);
    window_add_event_listener(manager, "FolderUngrouped", manager);
    window_add_event_listener(manager, "TabSelect", manager);
    window_add_event_listener(manager, "TabOpen", manager);
    // JS: const onNewFolder = this.#onNewFolder.bind(this);
    // (the bind ONCE — the SAME bound handle travels to BOTH
    // elements.)
    let on_new_folder = bind_on_new_folder(manager);
    // JS: document
    //       .getElementById("zen-context-menu-new-folder")
    //       .addEventListener("command", onNewFolder);
    let el1 = get_element_by_id("zen-context-menu-new-folder");
    element_add_event_listener(el1, "command", on_new_folder);
    // JS: document
    //       .getElementById("zen-context-menu-new-folder-toolbar")
    //       .addEventListener("command", onNewFolder);
    let el2 = get_element_by_id("zen-context-menu-new-folder-toolbar");
    element_add_event_listener(el2, "command", on_new_folder);
    // JS: this.#initMoveTabToFolder();
    init_move_tab_to_folder(manager);
    // JS: SessionStore.promiseInitialized.then(() => {
    //       gBrowser.tabContainer.addEventListener(
    //         "dragstart",
    //         this.cancelPopupTimer.bind(this)
    //       );
    //     });
    // (the callback REGISTERED now — its body runs ONLY when the
    // host fires the promise: the bind + the container read
    // happen at FIRE time, not at registration.)
    promise_initialized_then(Box::new(move || {
        let bound = bind_cancel_popup_timer(manager);
        let container = get_tab_container();
        container_add_event_listener(container, "dragstart", bound);
    }));
}

/// Clean-room `async on_TabSelect(event)` (Q1125 —
/// `src/zen/folders/ZenFolders.mjs:403`, size 24): the tab-
/// select handler — the glance lookup (event.target → tab);
/// `tab?.group` (the OPTIONAL CHAINING — an absent tab → group
/// null); the split-view mapping (group?.hasAttribute(«split-
/// view-group») → group = group?.group — the B155 precedent);
/// the `!group?.isZenFolder` guard (null → !null → true →
/// RETURN); the collapsedRoot read (the rootMostCollapsedFolder
/// sibling — B156) + the null guard; the WHILE loop: has-active
/// write («true» VERBATIM) → await animateSelect (the Q1191
/// sibling seam — complex, host-composed) → RE-READ the getter
/// ONLY on the expanded branch (the falsy branch NULLS it — the
/// loop ends); invalidateCachedTabs LAST (only after loop end).
/// 9 args — the too-many-arguments precedent. Probe b158_probe.js
/// S1–S9, P20–P21.
#[allow(clippy::too_many_arguments)]
pub fn on_tab_select(
    // (the event's target handle — the ONLY member the JS body
    // reads: `event.target`.)
    event_target: u64,
    get_tab_or_glance_parent: impl FnOnce(u64) -> Option<u64>,
    get_group: impl Fn(u64) -> Option<u64>,
    has_attribute: impl Fn(u64, &str) -> bool,
    is_zen_folder: impl Fn(u64) -> bool,
    get_root_most_collapsed_folder: impl Fn(u64) -> Option<u64>,
    set_attribute: impl Fn(u64, &str, &str),
    animate_select: impl Fn(u64) -> bool,
    invalidate_cached_tabs: impl FnOnce(),
) {
    // JS: const tab = gZenGlanceManager.getTabOrGlanceParent(event.target);
    let tab = get_tab_or_glance_parent(event_target);
    // JS: let group = tab?.group;
    // (the optional chaining: an absent tab → group stays null
    // — the group read NEVER runs.)
    let mut group = match tab {
        Some(t) => get_group(t),
        None => None,
    };
    // JS: if (group?.hasAttribute("split-view-group")) {
    //       group = group?.group;
    //     }
    if let Some(g) = group {
        if has_attribute(g, "split-view-group") {
            group = get_group(g);
        }
    }
    // JS: if (!group?.isZenFolder) { return; }
    // (null → !null → true → RETURN.)
    let group = match group {
        None => return,
        Some(g) => {
            if !is_zen_folder(g) {
                return;
            }
            g
        }
    };
    // JS: let collapsedRoot = group.rootMostCollapsedFolder;
    let mut collapsed_root = get_root_most_collapsed_folder(group);
    // JS: if (!collapsedRoot) { return; }
    if collapsed_root.is_none() {
        return;
    }
    // JS: while (collapsedRoot) {
    //       collapsedRoot.setAttribute("has-active", "true");
    //       const expanded = await this.animateSelect(collapsedRoot);
    //       collapsedRoot = expanded ? group.rootMostCollapsedFolder : null;
    //     }
    // (the RE-READ of the getter ONLY on the expanded branch —
    // the falsy branch NULLS it; the null re-read ends the loop
    // — exactly the JS while-condition re-check.)
    while let Some(root) = collapsed_root {
        collapsed_root = {
            // JS: collapsedRoot.setAttribute("has-active", "true");
            set_attribute(root, "has-active", "true");
            // JS: const expanded = await this.animateSelect(collapsedRoot);
            let expanded = animate_select(root);
            // JS: collapsedRoot = expanded ? group.rootMostCollapsedFolder : null;
            if expanded {
                get_root_most_collapsed_folder(group)
            } else {
                None
            }
        };
    }
    // JS: gBrowser.tabContainer._invalidateCachedTabs();
    invalidate_cached_tabs();
}

/// Clean-room `#initMoveTabToFolder()` (Q1119 —
/// `src/zen/folders/ZenFolders.mjs:252`, size 60): the move-to-
/// folder menu wiring — the menu lookup («context_zenMoveToFolder»
/// VERBATIM) + the THREE listener registrations IN ORDER
/// (popupshowing → popuphidden → command — literals VERBATIM).
/// The listener BODIES are PORT-OWNED (the B150/B069
/// init_links/init_updater precedent — `Box<dyn FnMut(u64) +
/// 'static>`; the boxes fire REPEATEDLY — the listeners persist:
/// no `{once: true}`, no self-removal — the FnMut shape). The
/// tabs ternary (`contextTab?.multiselected ? selectedTabs :
/// [contextTab]`) is PORT logic needed by TWO closures — the
/// Rust ownership forbids sharing impl-Fn seams between two
/// boxed closures → the trio is DUPLICATED (the QUESTIONS.md
/// Q25 default: full port ownership + duplication; flat-seams-
/// only convention). The Q1120 filter sibling (Q1120 —
/// `callbacks_ops::filter`) is FAMILY-COMPOSED (the B150
/// precedent — the five filter seams forwarded with `&mut`
/// reborrows). The `contextTab` NULL quirk (`[null]` singleton
/// branch) — the host contract (the context menu opens on a
/// tab; the defined-handle carrier, the B096 ambient precedent)
/// — recorded in FINDINGS. 29 args — the too-many-arguments
/// precedent (QUESTIONS.md Q25). Probe b159_probe.js M1–M9,
/// P20–P21.
#[allow(clippy::too_many_arguments)] // 29 flat seams — QUESTIONS.md Q25 (the flat-seams-only convention).
pub fn init_move_tab_to_folder(
    // — the registration level —
    get_element_by_id: impl FnOnce(&str) -> u64,
    add_event_listener: impl Fn(u64, &str, Box<dyn FnMut(u64) + 'static>),
    // — the popupshowing body (FIRE-time seams) —
    query_selector: impl Fn(u64, &str) -> u64 + 'static,
    get_context_tab: impl Fn() -> u64 + 'static,
    is_multiselected: impl Fn(u64) -> bool + 'static,
    get_selected_tabs: impl Fn() -> Vec<u64> + 'static,
    get_tab_groups: impl Fn() -> Vec<u64> + 'static,
    // — the Q1120 filter composition (family-forwarded) —
    mut is_zen_folder: impl FnMut(u64) -> bool + 'static,
    mut is_live_folder: impl FnMut(u64) -> bool + 'static,
    mut get_space_id: impl FnMut(u64, &str) -> Option<u64> + 'static,
    mut get_active_workspace: impl FnMut() -> Option<u64> + 'static,
    mut get_tab_group: impl FnMut(u64) -> Option<u64> + 'static,
    // — the popupshowing menu-item build —
    set_hidden: impl Fn(u64, bool) + 'static,
    get_icon_url: impl Fn(u64) -> Option<String> + 'static,
    create_xule_element: impl Fn(&str) -> u64 + 'static,
    get_label: impl Fn(u64) -> String + 'static,
    set_attribute: impl Fn(u64, &str, &str) + 'static,
    class_list_add: impl Fn(u64, &str) + 'static,
    set_group: impl Fn(u64, u64) + 'static,
    before: impl Fn(u64, u64) + 'static,
    // — the popuphidden body —
    query_selector_all: impl Fn(u64, &str) -> Vec<u64> + 'static,
    delete_group: impl Fn(u64) + 'static,
    remove: impl Fn(u64) + 'static,
    // — the command body (the tabs trio DUPLICATED — the Q25
    // ownership fork: the second closure needs its own copies.)
    class_list_contains: impl Fn(u64, &str) -> bool + 'static,
    get_target_group: impl Fn(u64) -> Option<u64> + 'static,
    get_context_tab_command: impl Fn() -> u64 + 'static,
    is_multiselected_command: impl Fn(u64) -> bool + 'static,
    get_selected_tabs_command: impl Fn() -> Vec<u64> + 'static,
    add_tabs_to_group: impl Fn(u64, Vec<u64>) + 'static,
) {
    // JS: const moveTabToFolderMenu = document.getElementById(
    //       "context_zenMoveToFolder");
    let menu = get_element_by_id("context_zenMoveToFolder");
    // JS: moveTabToFolderMenu.addEventListener("popupshowing", () => {...});
    let menu_showing = menu;
    add_event_listener(
        menu,
        "popupshowing",
        Box::new(move |event_handle: u64| {
            // (the popupshowing body IGNORES the event handle —
            // the JS closure takes no parameter.)
            let _ = event_handle;
            // JS: const separator = moveTabToFolderMenu.querySelector("menuseparator");
            let separator = query_selector(menu_showing, "menuseparator");
            // JS: let tabs = TabContextMenu.contextTab?.multiselected
            //       ? gBrowser.selectedTabs
            //       : [TabContextMenu.contextTab];
            let context_tab = get_context_tab();
            let tabs = if is_multiselected(context_tab) {
                get_selected_tabs()
            } else {
                vec![context_tab]
            };
            // JS: let groups = gBrowser.tabGroups.filter(group => {...});
            // (the Q1120 sibling FAMILY-COMPOSED — the seams
            // forwarded with &mut reborrows.)
            let tab_groups = get_tab_groups();
            let groups = super::callbacks_ops::filter(
                &tab_groups,
                &tabs,
                &mut is_zen_folder,
                &mut is_live_folder,
                &mut get_space_id,
                &mut get_active_workspace,
                &mut get_tab_group,
            );
            // JS: separator.hidden = groups.length === 0;
            set_hidden(separator, groups.is_empty());
            // JS: for (const group of groups) {...}
            for &group in &groups {
                // JS: const icon = group.iconURL;
                let icon = get_icon_url(group);
                // JS: const menuItem = document.createXULElement("menuitem");
                let menu_item = create_xule_element("menuitem");
                // JS: menuItem.setAttribute("label", group.label);
                let label = get_label(group);
                set_attribute(menu_item, "label", &label);
                // JS: menuItem.classList.add("context-zen-move-to-folder-item");
                class_list_add(menu_item, "context-zen-move-to-folder-item");
                // JS: if (icon) {
                //       menuItem.setAttribute("image", icon);
                //     }
                // (the host contract: the falsy iconURL (null/
                // undefined/empty) arrives as None.)
                if let Some(icon) = icon {
                    set_attribute(menu_item, "image", &icon);
                }
                // JS: menuItem._group = group;
                set_group(menu_item, group);
                // JS: separator.before(menuItem);
                before(separator, menu_item);
            }
        }),
    );
    // JS: moveTabToFolderMenu.addEventListener("popuphidden", () => {...});
    let menu_hidden = menu;
    add_event_listener(
        menu,
        "popuphidden",
        Box::new(move |event_handle: u64| {
            let _ = event_handle;
            // JS: const items = moveTabToFolderMenu.querySelectorAll(
            //       ".context-zen-move-to-folder-item");
            let items = query_selector_all(menu_hidden, ".context-zen-move-to-folder-item");
            // JS: for (const item of items) {
            //       delete item._group;
            //       item.remove();
            //     }
            for &item in &items {
                delete_group(item);
                remove(item);
            }
        }),
    );
    // JS: moveTabToFolderMenu.addEventListener("command", event => {...});
    add_event_listener(
        menu,
        "command",
        Box::new(move |event_target: u64| {
            // JS: if (!event.target.classList.contains("context-zen-move-to-folder-item")) {
            //       return;
            //     }
            if !class_list_contains(event_target, "context-zen-move-to-folder-item") {
                return;
            }
            // JS: const group = event.target._group;
            //     if (!group) {
            //       return;
            //     }
            let group = match get_target_group(event_target) {
                Some(g) => g,
                None => return,
            };
            // JS: let tabs = TabContextMenu.contextTab?.multiselected
            //       ? gBrowser.selectedTabs
            //       : [TabContextMenu.contextTab];
            // (the SECOND computation — the duplicated trio, the
            // Q25 fork.)
            let context_tab = get_context_tab_command();
            let tabs = if is_multiselected_command(context_tab) {
                get_selected_tabs_command()
            } else {
                vec![context_tab]
            };
            // JS: group.addTabs(tabs);
            add_tabs_to_group(group, tabs);
        }),
    );
}

/// Clean-room `highlightGroupOnDragOver(folder, movingTabs =
/// null)` (Q1167 — `src/zen/folders/ZenFolders.mjs:1450`, size
/// 27): the drag-over folder highlight gate. TWO guards + the
/// THREE-clause condition + the highlight body. The
/// `#lastHighlightedGroup` field is READ ONCE at the top (the
/// host contract — no reentrant mutation mid-call; the JS reads
/// it repeatedly but nothing writes between the reads except
/// the guard-2 null-write the port performs). The NULL-vs-NULL
/// guard-1 quirk (`folder === last` with both NULL → TRUE —
/// `null === null`) — the defined-handle carrier, FINDINGS.
/// The `movingTabs?.some(...)` NULL quirk: a NULL movingTabs
/// makes the optional chain yield undefined → the third clause
/// `!(true && undefined)` → TRUE (the some NEVER runs) —
/// FINDINGS. The `#ZEN_MAX_SUBFOLDERS` pref value («zen.folders.
/// max-subfolders», default 5) — a host read seam (the JS field
/// is set once at construction — the host owns the pref read).
/// Probe b160_probe.js H1–H14, P20–P21.
#[allow(clippy::too_many_arguments)] // 11 args — the flat-seams convention.
pub fn highlight_group_on_drag_over(
    // (the JS default param `movingTabs = null` — the caller
    // passes None.)
    folder: Option<u64>,
    moving_tabs: Option<&[u64]>,
    get_last_highlighted_group: impl Fn() -> Option<u64>,
    mut set_last_highlighted_group: impl FnMut(Option<u64>),
    is_collapsed: impl Fn(u64) -> bool,
    update_folder_icon: impl Fn(u64, &str),
    is_zen_folder: impl Fn(u64) -> bool,
    has_attribute: impl Fn(u64, &str) -> bool,
    get_level: impl Fn(u64) -> u64,
    get_max_subfolders: impl Fn() -> u64,
    is_tab_group_label: impl Fn(u64) -> bool,
) -> bool {
    // JS: const last = this.#lastHighlightedGroup; (read ONCE —
    // the host contract above.)
    let last = get_last_highlighted_group();
    // JS: if (folder === this.#lastHighlightedGroup) { return true; }
    // (the NULL-vs-NULL quirk: None == None → true.)
    if folder == last {
        return true;
    }
    // JS: if (this.#lastHighlightedGroup &&
    //       this.#lastHighlightedGroup !== folder) {
    //       if (this.#lastHighlightedGroup.collapsed) {
    //         this.updateFolderIcon(this.#lastHighlightedGroup, "close");
    //       }
    //       this.#lastHighlightedGroup = null;
    //     }
    // (the truthiness: Some only; the null-write ALWAYS — even
    // without the icon.)
    if let Some(last_group) = last {
        if Some(last_group) != folder {
            if is_collapsed(last_group) {
                update_folder_icon(last_group, "close");
            }
            set_last_highlighted_group(None);
        }
    }
    // JS: if (folder?.isZenFolder && (!folder.hasAttribute("split-view-group") ||
    //       !folder.hasAttribute("selected")) && !(folder.level >= this.#ZEN_MAX_SUBFOLDERS &&
    //       movingTabs?.some(t => gBrowser.isTabGroupLabel(t)))) {
    // (folder NULL → the optional chain yields undefined → falsy
    // → && short-circuit → FALSE — AFTER guard 2 ran.)
    if let Some(f) = folder {
        if is_zen_folder(f) {
            // (the || short-circuit: no split-view → the
            // selected probe NEVER runs.)
            let second = if !has_attribute(f, "split-view-group") {
                true
            } else {
                !has_attribute(f, "selected")
            };
            if second {
                // (the third clause: the level read BEFORE the
                // pref read — the JS left-to-right order.)
                let level = get_level(f);
                let max = get_max_subfolders();
                let third = if level < max {
                    // (the && short-circuit: the some NEVER runs.)
                    true
                } else {
                    // (the ?. NULL quirk: a NULL movingTabs →
                    // undefined → !(true && undefined) → TRUE.)
                    match moving_tabs {
                        None => true,
                        Some(tabs) => !tabs.iter().any(|&t| is_tab_group_label(t)),
                    }
                };
                if third {
                    // JS: if (folder.collapsed) {
                    //       this.updateFolderIcon(folder, "open");
                    //     }
                    if is_collapsed(f) {
                        update_folder_icon(f, "open");
                    }
                    // JS: this.#lastHighlightedGroup = folder;
                    //     return true;
                    set_last_highlighted_group(Some(f));
                    return true;
                }
            }
        }
    }
    // JS: return false;
    false
}
