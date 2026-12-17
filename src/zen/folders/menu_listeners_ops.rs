// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room ports of the ZenFolders folder-actions context-menu
//! listener callbacks (the B146 cluster): the THREE `addEventListener`
//! callback bodies of `#initFolderActionsMenu` that the JS audit
//! line-matches as definitions — ONE dispatch with a site enum (the
//! B120 `add_event_listener` precedent: several queue rows, one
//! port). The generic name is NOT re-exported at the folders level
//! (FOUR `add_event_listener` already exist across the zen-glob
//! modules — common/boosts/spaces/about; a folders-level re-export
//! would mine the zen glob) — module-path access only (the B145
//! precedent). Probe: /tmp/opencode/b146_probe.js (P1–P9).

/// The listener-site discriminator of the THREE registration sites
/// of `#initFolderActionsMenu`: which addEventListener callback body
/// the dispatch models (the B120 `SpaceEventSite` precedent).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FolderMenuSite {
    /// The per-workspace menuitem `"command"` listener
    /// (`ZenFolders.mjs:141`, Q1114) — the change-folder-space
    /// action behind the #lastFolderContextMenu guard. Uses
    /// `last_folder` (guard) + `target` (the attribute read via
    /// the seam) ONLY.
    WorkspaceItemCommand,
    /// The menu `"popuphidden"` listener (`ZenFolders.mjs:154`,
    /// Q1115 — registered `{ once: true }`, registration metadata
    /// the port does NOT model) — the identity-guarded state
    /// clear. Uses `target` + `menu` ONLY.
    PopupHidden,
    /// The menu `"command"` listener (`ZenFolders.mjs:164`, Q1116)
    /// — the EIGHT-case switch over the clicked menuitem id. Uses
    /// `last_folder` (guard) + `target_id` (the switch) + `event`
    /// (the unloadAllTabs payload) ONLY.
    MenuCommand,
}

/// The menu command a `"context_zen*"` id selects (the
/// `ZenFolders.mjs:167-192` switch cases — the variant names pin
/// the METHOD and its RECEIVER group: the first five are methods
/// on the FOLDER handle, the middle two are HOST (`this`) methods,
/// the last is the EXTERNAL `gZenShareManager`). The payload is
/// the folder handle (#lastFolderContextMenu, unwrapped by the
/// guard); `UnloadAllTabs` ALSO carries the event handle
/// (`unloadAllTabs(event)` — the only case that receives it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FolderMenuCommand {
    /// `"context_zenFolderRename"` — `folder.rename()` (:169).
    RenameFolder(u64),
    /// `"context_zenFolderUnpack"` — `folder.unpackTabs()` (:172).
    UnpackTabs(u64),
    /// `"context_zenFolderUnloadAll"` — `folder.unloadAllTabs(event)`
    /// (:175) — `(folder, event)`.
    UnloadAllTabs(u64, u64),
    /// `"context_zenFolderNewSubfolder"` — `folder.createSubfolder()`
    /// (:178).
    CreateSubfolder(u64),
    /// `"context_zenFolderDelete"` — `folder.delete()` (:181).
    DeleteFolder(u64),
    /// `"context_zenFolderToSpace"` — `this.convertFolderToSpace(folder)`
    /// (:184) — a HOST method, NOT a folder method. NOTE the
    /// name distinction from site 1's `changeFolderToSpace` effect
    /// (probe P9c — change ≠ convert).
    ConvertFolderToSpace(u64),
    /// `"context_zenFolderChangeIcon"` — `this.changeFolderUserIcon(folder)`
    /// (:187) — a HOST method.
    ChangeFolderUserIcon(u64),
    /// `"context_zenShareFolder"` — `gZenShareManager.shareFolder(folder)`
    /// (:190) — the EXTERNAL share manager.
    ShareFolder(u64),
}

/// The effect a guarded callback produces (the host performs the
/// actions; the guards + the switch decide WHICH fires — the B120
/// effect-return pattern).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FolderMenuEffect {
    /// A guard did not pass (the :142/:165 early returns —
    /// #lastFolderContextMenu is falsy), the :156 identity check
    /// failed, or the switch hit NO case (a stray menuitem id —
    /// the switch has NO default) — NOTHING fires.
    None,
    /// `this.#lastFolderContextMenu = null` (:157 — the
    /// popuphidden identity path).
    ClearLastFolder,
    /// `this.changeFolderToSpace(folder, spaceId)` (:144-147 — the
    /// site-1 action). `space_id` None ≡ null (the absent attribute
    /// — the null TRAVELS to the action; changeFolderToSpace's
    /// null handling is its own queue line).
    ChangeFolderToSpace(u64, Option<u64>),
    /// The selected switch command (with its receiver-pinned
    /// variant).
    Command(FolderMenuCommand),
}

/// Clean-room `addEventListener` dispatch of the folder-actions
/// context-menu callbacks — THREE sites in ONE dispatch (the B120
/// precedent): the workspace-menuitem `"command"` guard+action
/// (`ZenFolders.mjs:141`, Q1114), the popuphidden identity clear
/// (:154, Q1115), and the menu `"command"` EIGHT-case switch
/// (:164, Q1116). The shared `#lastFolderContextMenu` state is the
/// `last_folder` parameter (the popuphidden site decides its
/// clear via the effect). The `zen-workspace-id` attribute name is
/// the port's VERBATIM literal — the seam receives it (the B145
/// `filter` precedent); the seam models
/// `event.target.closest("menuitem").getAttribute(...)` (the
/// closest() null-throw is LATENT — the listener is registered ON
/// a menuitem, so closest returns the item itself; host contract).
/// Per site, ONLY the listed seams/params fire (the others are
/// ignored — `FolderMenuSite` documents which). Probe b146_probe.js
/// P1–P9.
pub fn add_event_listener(
    site: FolderMenuSite,
    last_folder: Option<u64>,
    menu: u64,
    target: u64,
    target_id: &str,
    event: u64,
    mut get_workspace_id: impl FnMut(u64, &str) -> Option<u64>,
) -> FolderMenuEffect {
    match site {
        FolderMenuSite::WorkspaceItemCommand => {
            // JS (:141-143): if (!this.#lastFolderContextMenu) {
            //                  return; }
            let folder = match last_folder {
                None => return FolderMenuEffect::None,
                Some(f) => f,
            };
            // JS (:144-147): this.changeFolderToSpace(
            //   this.#lastFolderContextMenu,
            //   event.target.closest("menuitem").getAttribute(
            //     "zen-workspace-id"));
            FolderMenuEffect::ChangeFolderToSpace(
                folder,
                get_workspace_id(target, "zen-workspace-id"),
            )
        }
        FolderMenuSite::PopupHidden => {
            // JS (:156-158): if (event.target === folderActionsMenu) {
            //   this.#lastFolderContextMenu = null; }
            // The STRICT identity decides the clear.
            if target == menu {
                FolderMenuEffect::ClearLastFolder
            } else {
                FolderMenuEffect::None
            }
        }
        FolderMenuSite::MenuCommand => {
            // JS (:164-166): if (!this.#lastFolderContextMenu) {
            //                  return; }
            let folder = match last_folder {
                None => return FolderMenuEffect::None,
                Some(f) => f,
            };
            // JS (:167-192): switch (event.target.id) { ... } — the
            // EIGHT cases below (VERBATIM literals); NO default
            // case — a stray id fires NOTHING (probe P8).
            match target_id {
                "context_zenFolderRename" => {
                    FolderMenuEffect::Command(FolderMenuCommand::RenameFolder(folder))
                }
                "context_zenFolderUnpack" => {
                    FolderMenuEffect::Command(FolderMenuCommand::UnpackTabs(folder))
                }
                "context_zenFolderUnloadAll" => {
                    FolderMenuEffect::Command(FolderMenuCommand::UnloadAllTabs(folder, event))
                }
                "context_zenFolderNewSubfolder" => {
                    FolderMenuEffect::Command(FolderMenuCommand::CreateSubfolder(folder))
                }
                "context_zenFolderDelete" => {
                    FolderMenuEffect::Command(FolderMenuCommand::DeleteFolder(folder))
                }
                "context_zenFolderToSpace" => {
                    FolderMenuEffect::Command(FolderMenuCommand::ConvertFolderToSpace(folder))
                }
                "context_zenFolderChangeIcon" => {
                    FolderMenuEffect::Command(FolderMenuCommand::ChangeFolderUserIcon(folder))
                }
                "context_zenShareFolder" => {
                    FolderMenuEffect::Command(FolderMenuCommand::ShareFolder(folder))
                }
                _ => FolderMenuEffect::None,
            }
        }
    }
}
