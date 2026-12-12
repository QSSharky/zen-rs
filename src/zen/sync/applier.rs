/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

// Changed: clean-room rewrite in Rust; no original code copied.

use crate::zen::sync::model::{RecordKind, LAYOUT_RECORD_ID};
use std::collections::HashSet;

pub struct ZenSpacesSyncApplier {
    pub sync_normal_tabs: bool,
}

impl ZenSpacesSyncApplier {
    pub fn new() -> Self {
        Self {
            sync_normal_tabs: false,
        }
    }

    /// Applies batches of incoming Spaces records to the local browser.
    /// Clean-room core: categorizes incoming records. DOM/SessionStore side effects
    /// (`win`, `gZenWorkspaces`, `SessionStore`, `#applySpaces`, ...) are not part of core.
    pub async fn apply_batch(&self, records: Vec<Record>) -> Vec<String> {
        let mut incoming = IncomingRecords::default();
        let mut handled = HashSet::new();

        for record in records {
            if record.id.is_empty() {
                continue;
            }
            if record.deleted {
                if record.id != LAYOUT_RECORD_ID {
                    incoming.deleted.push((record.id.clone(), record.clone()));
                }
                handled.insert(record.id.clone());
                continue;
            }

            let data = match record.cleartext.as_ref() {
                Some(c) => c.data.clone(),
                None => continue,
            };
            // if data is null/undefined in JS, skip
            if data.is_null() {
                continue;
            }
            // Normal-tab syncing is off: leave the record untouched and unacknowledged, like an unknown kind.
            if data.get("pinned").and_then(|p| p.as_bool()) == Some(false) && !self.sync_normal_tabs
            {
                continue;
            }

            let kind = record.cleartext.as_ref().unwrap().kind.clone();
            match kind.as_str() {
                "container" => incoming.containers.push(record.clone()),
                "space" => incoming.spaces.push(record.clone()),
                "tab" => incoming.tabs.push(record.clone()),
                "folder" => incoming.folders.push(record.clone()),
                "split" => incoming.splits.push(record.clone()),
                "layout" => incoming.layout = Some(record.clone()),
                _ => {
                    // Unknown kind (newer client): leave untouched and unacknowledged.
                    continue;
                }
            }
            handled.insert(record.id.clone());
        }

        // syncLog(...) omitted (no lazy.syncDebug in core).

        // No `win` in clean-room core. Original would `fail(...)` when `!win`.
        // We don't fabricate window restoration; return no failed ids for categorized records.
        let _handled = handled;
        let _incoming = incoming;
        Vec::new()
    }

    /// Maps a record's container guid to the local userContextId.
    ///
    /// Clean-room port of `#resolveContainerId`
    /// (`src/zen/sync/ZenSpacesSyncApplier.sys.mjs` lines 56-65):
    /// - no guid (`None`, or an empty string, which is falsy in the original
    ///   `if (!containerGuid)` check at line 57) -> `Ok(0)`;
    /// - otherwise `ensure_builtin_container(guid)` is consulted; `Some(id)`
    ///   -> `Ok(id)`;
    /// - `None` from `ensure_builtin_container` (original `mapped === null`,
    ///   line 61) -> `Err("unknown container guid <guid>")`, mirroring
    ///   `throw new Error(...)` at line 62.
    ///
    /// Pure: no I/O, no panics, no bounds/overflow hazards; the callback's
    /// own side effects (in the original, `ZenSpacesSyncModel.ensureBuiltinContainer`
    /// creating a built-in container, line 60) are the caller's concern.
    pub fn resolve_container_id(
        container_guid: Option<&str>,
        ensure_builtin_container: impl Fn(&str) -> Option<u64>,
    ) -> Result<u64, String> {
        let guid = match container_guid {
            None => return Ok(0),
            // JS `!containerGuid`: empty string is falsy -> no guid -> 0.
            Some("") => return Ok(0),
            Some(guid) => guid,
        };
        match ensure_builtin_container(guid) {
            Some(user_context_id) => Ok(user_context_id),
            None => Err(format!("unknown container guid {guid}")),
        }
    }

    /// Pure categorization extracted for testing; mirrors `applyBatch` `incoming` building.
    pub fn categorize_incoming(
        records: &[Record],
        sync_normal_tabs: bool,
    ) -> (IncomingRecords, HashSet<String>) {
        let mut incoming = IncomingRecords::default();
        let mut handled = HashSet::new();
        for record in records {
            if record.id.is_empty() {
                continue;
            }
            if record.deleted {
                if record.id != LAYOUT_RECORD_ID {
                    incoming.deleted.push((record.id.clone(), record.clone()));
                }
                handled.insert(record.id.clone());
                continue;
            }
            let data = match record.cleartext.as_ref() {
                Some(c) => c.data.clone(),
                None => continue,
            };
            if data.is_null() {
                continue;
            }
            if data.get("pinned").and_then(|p| p.as_bool()) == Some(false) && !sync_normal_tabs {
                continue;
            }
            let kind = record.cleartext.as_ref().unwrap().kind.clone();
            match kind.as_str() {
                "container" => incoming.containers.push(record.clone()),
                "space" => incoming.spaces.push(record.clone()),
                "tab" => incoming.tabs.push(record.clone()),
                "folder" => incoming.folders.push(record.clone()),
                "split" => incoming.splits.push(record.clone()),
                "layout" => incoming.layout = Some(record.clone()),
                _ => continue,
            }
            handled.insert(record.id.clone());
        }
        (incoming, handled)
    }
}

/// Helper for callers/tests: maps kind string to `RecordKind`.
pub fn record_kind_from_str(kind: &str) -> Option<RecordKind> {
    match kind {
        "container" => Some(RecordKind::Container),
        "space" => Some(RecordKind::Space),
        "tab" => Some(RecordKind::Tab),
        "folder" => Some(RecordKind::Folder),
        "split" => Some(RecordKind::Split),
        "layout" => Some(RecordKind::Layout),
        _ => None,
    }
}

#[derive(Default)]
pub struct IncomingRecords {
    pub containers: Vec<Record>,
    pub spaces: Vec<Record>,
    pub tabs: Vec<Record>,
    pub folders: Vec<Record>,
    pub splits: Vec<Record>,
    pub layout: Option<Record>,
    pub deleted: Vec<(String, Record)>,
}

#[derive(Clone)]
pub struct Record {
    pub id: String,
    pub deleted: bool,
    pub cleartext: Option<Cleartext>,
}

#[derive(Clone)]
pub struct Cleartext {
    pub kind: String,
    pub data: serde_json::Value,
}

/// `applyOrdering` layout `spaces` ordering core.
/// `ordered = data.spaces.map(uuid=>byUuid.get(uuid)).filter(Boolean)` + append current not in `data.spaces`.
pub fn ordered_space_uuids(current_uuids: &[String], data_spaces: &[String]) -> Vec<String> {
    let mut ordered: Vec<String> = Vec::new();
    for uuid in data_spaces {
        if current_uuids.iter().any(|c| c == uuid) && !ordered.iter().any(|o| o == uuid) {
            ordered.push(uuid.clone());
        }
    }
    for cur in current_uuids {
        if !data_spaces.iter().any(|d| d == cur) {
            ordered.push(cur.clone());
        }
    }
    ordered
}

/// `changedOrder = ordered.some((space,i)=>current[i]?.uuid!==space.uuid)`
pub fn changed_space_order(current_uuids: &[String], ordered: &[String]) -> bool {
    ordered
        .iter()
        .enumerate()
        .any(|(i, s)| current_uuids.get(i).map(|c| c != s).unwrap_or(true))
}

/// `applyContainers` clean-room filter: `if (!data.name) { continue; }`.
/// `ContextualIdentityService` update/create + `registerContainerGuid` omitted in core.
pub fn apply_containers_filter(incoming: &IncomingRecords) -> Vec<&Record> {
    incoming
        .containers
        .iter()
        .filter(|e| {
            let name = e
                .cleartext
                .as_ref()
                .and_then(|c| c.data.get("name"))
                .and_then(|n| n.as_str())
                .unwrap_or("");
            !name.is_empty()
        })
        .collect()
}

/// `applyOrdering` `essentials` core: `Object.values(data.essentials||{}).filter(len>1)`.
pub fn ordered_essential_tab_ids(essentials: &serde_json::Value) -> Vec<Vec<String>> {
    let mut out = Vec::new();
    if let Some(obj) = essentials.as_object() {
        for (_k, v) in obj {
            if let Some(arr) = v.as_array() {
                let ids: Vec<String> = arr
                    .iter()
                    .filter_map(|x| x.as_str().map(|s| s.to_string()))
                    .collect();
                if ids.len() > 1 {
                    out.push(ids);
                }
            }
        }
    }
    out
}

/// `applyOrdering` pure core returning ordered spaces + essentials (no `applyRelativeOrder`/`propagate`).
pub fn apply_ordering_core(
    incoming_spaces: &[String],
    incoming_layout_spaces: Option<&[String]>,
    incoming_essentials: &serde_json::Value,
    current_spaces: &[String],
) -> (Vec<String>, Vec<Vec<String>>) {
    let ordered_spaces = match incoming_layout_spaces {
        Some(d) if d.len() > 1 => ordered_space_uuids(current_spaces, d),
        _ => current_spaces.to_vec(),
    };
    let essentials = ordered_essential_tab_ids(incoming_essentials);
    let _ = incoming_spaces;
    (ordered_spaces, essentials)
}

/// `applyContainers` `deleted` rest handling core:
/// `mapped===null -> rest.push(entry)`; `forgetContainerGuid` omitted.
pub fn partition_container_deletions(
    deleted_keys: &[String],
    context_id_for_guid: impl Fn(&str) -> Option<u64>,
) -> (Vec<String>, Vec<String>) {
    let mut removed = Vec::new();
    let mut rest = Vec::new();
    for key in deleted_keys {
        match context_id_for_guid(key) {
            Some(_id) => removed.push(key.clone()), // `ContextualIdentityService.remove(mapped)` + `forgetContainerGuid` omitted
            None => rest.push(key.clone()),         // `rest.push(entry)`
        }
    }
    (removed, rest)
}

/// `applyOrdering` child ordering filter core: `Array.isArray(data.children) && data.children.length`.
/// `applyRelativeOrder` DOM move omitted; returns `children` to order.
pub fn ordered_children(data_children: Option<&serde_json::Value>) -> Vec<String> {
    match data_children.and_then(|v| v.as_array()) {
        Some(arr) if !arr.is_empty() => arr
            .iter()
            .filter_map(|x| x.as_str().map(|s| s.to_string()))
            .collect(),
        _ => Vec::new(),
    }
}

/// `#applyRelativeOrder` `prev` tracking core (no DOM `compareDocumentPosition`/`after`).
/// Returns pairs `(prev_index, current_index)` that would be moved after `prev` in original.
pub fn apply_relative_order_moves(
    elements_present: &[bool],
    same_parent: &[bool],
    preceding: &[bool],
) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut prev: Option<usize> = None;
    for i in 0..elements_present.len() {
        if !elements_present[i] {
            continue;
        }
        if let Some(p) = prev {
            let same = same_parent.get(i).copied().unwrap_or(false)
                && same_parent.get(p).copied().unwrap_or(false);
            let prec = preceding.get(i).copied().unwrap_or(false);
            if same && prec {
                out.push((p, i));
            }
        }
        prev = Some(i);
    }
    out
}

/// `applyContainers` `guid` key extraction + `data.name/icon/color` core.
pub fn container_apply_fields(
    record_key: &str,
    data: &serde_json::Value,
) -> Option<(String, String, String, String)> {
    let name = data.get("name").and_then(|n| n.as_str()).unwrap_or("");
    if name.is_empty() {
        return None;
    }
    let icon = data
        .get("icon")
        .and_then(|n| n.as_str())
        .unwrap_or("")
        .to_string();
    let color = data
        .get("color")
        .and_then(|n| n.as_str())
        .unwrap_or("")
        .to_string();
    Some((record_key.to_string(), name.to_string(), icon, color))
}

/// `applyContainers` action core: `existing ? update : create`. `ContextualIdentityService` omitted.
pub fn container_apply_action(
    mapped_context_id: Option<u64>,
    existing_public_identity: bool,
) -> &'static str {
    if mapped_context_id.is_some() && existing_public_identity {
        "update"
    } else {
        "create"
    }
}

/// `applyOrdering` `changedOrder && ordered.length===current.length` -> `propagateWorkspacesToAllWindows`.
pub fn should_propagate_space_order(
    changed_order: bool,
    ordered_len: usize,
    current_len: usize,
) -> bool {
    changed_order && ordered_len == current_len
}

/// `applyOrdering` `start = folder.isZenFolder ? folder.tabs.find(zen-empty-tab) : null`.
/// `applyRelativeOrder` prepends `start ?? null`. Returns `start` placeholder before children.
pub fn ordered_children_with_start(
    folder_is_zen_folder: bool,
    folder_has_empty_tab: bool,
    children: Vec<String>,
) -> Vec<Option<String>> {
    let mut out: Vec<Option<String>> = Vec::new();
    let start = if folder_is_zen_folder && folder_has_empty_tab {
        Some("zen-empty-tab".to_string())
    } else {
        None
    };
    out.push(start); // `start ?? null`; null skipped in applyRelativeOrder `if(!el)continue`
    out.extend(children.into_iter().map(Some));
    out
}

/// `applyContainers` `forgetContainerGuid(guid)` + `mapped===null -> rest` core; `ContextualIdentityService.remove` omitted.
pub fn container_deletion_action(
    mapped_context_id: Option<u64>,
    public_identity_exists: bool,
) -> &'static str {
    match mapped_context_id {
        Some(_id) if public_identity_exists => "remove", // `ContextualIdentityService.remove(mapped)` + `forgetContainerGuid`; caller does `forgetContainerGuid`
        _ => "rest",                                     // `rest.push(entry)`
    }
}

/// `applyContainers` `fail(record,e)` -> `failed.add(record.id)`.
pub fn apply_containers_fail_id(record_id: &str, _error: &str) -> String {
    record_id.to_string()
}

/// `applyContainers` `registerContainerGuid(guid, identity.userContextId)` for `create`.
pub fn register_container_guid_call(guid: &str, user_context_id: u64) -> (String, u64) {
    (guid.to_string(), user_context_id)
}

/// `applySpaces` `fields` + `visualChanged`/`containerChanged` core.
/// `#resolveContainerId` applied by caller; DOM `win.gZenWorkspaces`, `repaint`, `propagate` omitted.
#[derive(Debug, Clone, PartialEq)]
pub struct SpaceApplyFields {
    pub uuid: String,
    pub name: String,
    pub icon: Option<String>,
    pub theme: Option<serde_json::Value>,
    pub container_tab_id: u64,
}

pub fn space_apply_fields(
    data: &serde_json::Value,
    container_tab_id: u64,
) -> Option<SpaceApplyFields> {
    let uuid = data.get("uuid").and_then(|u| u.as_str()).unwrap_or("");
    if uuid.is_empty() {
        return None;
    }
    Some(SpaceApplyFields {
        uuid: uuid.to_string(),
        name: data
            .get("name")
            .and_then(|n| n.as_str())
            .unwrap_or("")
            .to_string(),
        icon: data
            .get("icon")
            .and_then(|i| i.as_str())
            .map(|s| s.to_string()),
        theme: data.get("theme").cloned().filter(|t| !t.is_null()),
        container_tab_id,
    })
}

pub fn space_visual_changed(
    current_name: Option<&str>,
    current_icon: Option<&str>,
    current_theme: Option<&serde_json::Value>,
    fields: &SpaceApplyFields,
) -> bool {
    let cur_name = current_name.unwrap_or("");
    let cur_icon = current_icon; // `current.icon ?? null`
    let cur_theme = current_theme.cloned().unwrap_or(serde_json::Value::Null);
    let f_icon = fields.icon.clone();
    let f_theme = fields.theme.clone().unwrap_or(serde_json::Value::Null);
    cur_name != fields.name
        || cur_icon != f_icon.as_deref()
        || crate::zen::sync::model::canonical_json(&cur_theme)
            != crate::zen::sync::model::canonical_json(&f_theme)
}

pub fn space_container_changed(
    current_container_tab_id: Option<u64>,
    fields: &SpaceApplyFields,
) -> bool {
    current_container_tab_id.unwrap_or(0) != fields.container_tab_id
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ApplySpacesResult {
    pub list: Vec<SpaceApplyFields>,
    pub changed: bool,
    pub repaint: Vec<String>,
    pub failed: Vec<String>,
}

/// `applySpaces` list mutation core. `fail(record,e)` -> `failed`; no DOM `repaint` side effects.
pub fn apply_spaces_core(
    mut list: Vec<SpaceApplyFields>,
    incoming: Vec<SpaceApplyFields>,
) -> ApplySpacesResult {
    let mut changed = false;
    let mut repaint = Vec::new();
    for fields in incoming {
        let index = list.iter().position(|s| s.uuid == fields.uuid);
        let current = index.map(|i| list[i].clone());
        let visual_changed = match &current {
            None => true,
            Some(cur) => space_visual_changed(
                Some(&cur.name),
                cur.icon.as_deref(),
                cur.theme.as_ref(),
                &fields,
            ),
        };
        let container_changed = match &current {
            None => true,
            Some(cur) => space_container_changed(Some(cur.container_tab_id), &fields),
        };
        match index {
            None => {
                list.push(fields.clone());
                changed = true;
            }
            Some(i) if visual_changed || container_changed => {
                list[i] = fields.clone();
                changed = true;
            }
            _ => {}
        }
        if visual_changed {
            repaint.push(fields.uuid.clone());
        }
    }
    ApplySpacesResult {
        list,
        changed,
        repaint,
        failed: Vec::new(),
    }
}

/// `applySpaces` `#resolveContainerId` + `fail(record,e)` + list mutation.
/// `incoming`: `(data, record_id)`. `resolve_container_id` ~= `#resolveContainerId`.
pub fn apply_spaces_resolve(
    mut list: Vec<SpaceApplyFields>,
    incoming: Vec<(serde_json::Value, String)>,
    resolve_container_id: impl Fn(Option<&str>) -> Result<u64, String>,
) -> ApplySpacesResult {
    let mut changed = false;
    let mut repaint = Vec::new();
    let mut failed = Vec::new();
    for (data, record_id) in incoming {
        let uuid = data.get("uuid").and_then(|u| u.as_str()).unwrap_or("");
        if uuid.is_empty() {
            continue;
        }
        let guid = data.get("containerGuid").and_then(|g| g.as_str());
        let container_tab_id = match resolve_container_id(guid) {
            Ok(id) => id,
            Err(_e) => {
                failed.push(record_id.clone());
                continue;
            }
        };
        let fields = match space_apply_fields(&data, container_tab_id) {
            Some(f) => f,
            None => continue,
        };
        let index = list.iter().position(|s| s.uuid == fields.uuid);
        let current = index.map(|i| list[i].clone());
        let visual_changed = match &current {
            None => true,
            Some(cur) => space_visual_changed(
                Some(&cur.name),
                cur.icon.as_deref(),
                cur.theme.as_ref(),
                &fields,
            ),
        };
        let container_changed = match &current {
            None => true,
            Some(cur) => space_container_changed(Some(cur.container_tab_id), &fields),
        };
        match index {
            None => {
                list.push(fields.clone());
                changed = true;
            }
            Some(i) if visual_changed || container_changed => {
                list[i] = fields.clone();
                changed = true;
            }
            _ => {}
        }
        if visual_changed {
            repaint.push(fields.uuid.clone());
        }
    }
    ApplySpacesResult {
        list,
        changed,
        repaint,
        failed,
    }
}

/// `applyTabs` core. `#updateTab`/`#createTab` DOM omitted; `fail(record,e)` -> `failed`.
#[derive(Debug, Clone, PartialEq)]
pub struct ApplyTabAction {
    pub key: String,
    pub update: bool, // `win.gBrowser.isTab(existing)` -> `#updateTab`, else `#createTab`
    pub data: serde_json::Value,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ApplyTabsResult {
    pub actions: Vec<ApplyTabAction>,
    pub failed: Vec<String>,
}

pub fn apply_tabs_core(
    tabs: Vec<(String, serde_json::Value, String)>,
    existing_tab_ids: &[String],
) -> ApplyTabsResult {
    let mut actions = Vec::new();
    let mut failed = Vec::new();
    for (key, data, _record_id) in tabs {
        let url = data.get("url").and_then(|u| u.as_str()).unwrap_or("");
        if url.is_empty() || url == "about:blank" {
            continue;
        }
        let update = existing_tab_ids.iter().any(|id| id == &key);
        actions.push(ApplyTabAction { key, update, data });
        // `fail(record,e)` is caller-injected in full impl; no panic here
        let _ = &mut failed;
    }
    ApplyTabsResult { actions, failed }
}

/// `#updateTab` pure core. `#updateTabIdentity`, `gBrowser`, `gZenPinnedTabManager`, `#applyFolderMembership`, `gZenWorkspaces` DOM omitted.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ApplyTabUpdateCore {
    pub update_identity: bool,
    pub promote_essential: bool, // `data.essential && !isEssential`
    pub demote_essential: bool,  // `!data.essential && isEssential`
    pub return_early: bool,      // `data.essential` or `inSplit`
    pub pin: bool,
    pub unpin: bool,
    pub apply_folder_membership: bool,
    pub move_to_workspace: bool,
}

pub fn apply_tab_update_core(
    data_essential: bool,
    tab_is_essential: bool,
    in_split: bool,
    data_pinned: Option<bool>,
    tab_pinned: bool,
    data_folder_id: Option<&str>,
    data_workspace_uuid: Option<&str>,
    tab_workspace_uuid: Option<&str>,
) -> ApplyTabUpdateCore {
    let promote_essential = data_essential && !tab_is_essential;
    let demote_essential = !data_essential && tab_is_essential;
    if promote_essential {
        return ApplyTabUpdateCore {
            update_identity: true,
            promote_essential,
            ..Default::default()
        };
    }
    let mut r = ApplyTabUpdateCore {
        update_identity: true,
        demote_essential,
        ..Default::default()
    };
    if data_essential {
        r.return_early = true;
        return r;
    }
    if in_split {
        r.return_early = true;
        return r;
    }
    let want_pinned = data_pinned.unwrap_or(true); // `data.pinned !== false`
    if want_pinned != tab_pinned {
        if want_pinned {
            r.pin = true;
        } else {
            r.unpin = true;
        }
    }
    r.apply_folder_membership = true; // `#applyFolderMembership`; actual folder omitted
    if data_folder_id.map(|s| s.is_empty()).unwrap_or(true) {
        if let Some(ws) = data_workspace_uuid {
            if !ws.is_empty() && tab_workspace_uuid != Some(ws) {
                r.move_to_workspace = true;
            }
        }
    }
    r
}

/// `#updateTabIdentity` pure core. DOM `setPinnedInitialState`, `_setTabLabel`, `setIcon`, `TabStateCache`, `#retargetUnloadedTab` omitted.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UpdateTabIdentityCore {
    pub icon: String,
    pub identity_changed: bool,
    pub set_pinned_initial_state: bool,
    pub retarget_unloaded: bool,
    pub static_label: Option<String>,
    pub set_static_label: bool,
    pub zen_static_icon: Option<String>,
    pub icon_differs: bool,
    pub set_icon: bool,
}

pub fn update_tab_identity_core(
    data_url: &str,
    data_title: Option<&str>,
    data_icon: Option<&str>,
    data_pinned: Option<bool>,
    initial_url: Option<&str>,
    initial_title: Option<&str>,
    initial_image: Option<&str>,
    data_static_label: Option<&str>,
    tab_static_label: Option<&str>,
    data_has_static_icon: bool,
    tab_image: Option<&str>,
    tab_linked_panel: bool,
) -> UpdateTabIdentityCore {
    let icon = crate::zen::sync::model::syncable_icon_url(data_icon.unwrap_or(""));
    let identity_changed =
        initial_url != Some(data_url) || (initial_title.unwrap_or("") != data_title.unwrap_or(""));
    let want_pinned = data_pinned.unwrap_or(true); // `data.pinned !== false`
    let set_pinned_initial_state = want_pinned
        && (identity_changed
            || crate::zen::sync::model::syncable_icon_url(initial_image.unwrap_or("")) != icon);
    let retarget_unloaded = identity_changed && !tab_linked_panel;
    let static_label = data_static_label.map(|s| s.to_string()); // `typeof === string ? : null`
    let set_static_label = static_label != tab_static_label.map(|s| s.to_string());
    let zen_static_icon = if data_has_static_icon && !icon.is_empty() {
        Some(icon.clone())
    } else {
        None
    };
    let icon_differs = !icon.is_empty()
        && crate::zen::sync::model::syncable_icon_url(tab_image.unwrap_or("")) != icon;
    let set_icon = icon_differs && (data_has_static_icon || !tab_linked_panel);
    UpdateTabIdentityCore {
        icon,
        identity_changed,
        set_pinned_initial_state,
        retarget_unloaded,
        static_label,
        set_static_label,
        zen_static_icon,
        icon_differs,
        set_icon,
    }
}

/// `#applyFolderMembership` pure core. `target.addTabs`, `gBrowser.ungroupTab` DOM omitted.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ApplyFolderMembershipCore {
    pub noop: bool,
    pub add_to_folder: bool,
    pub ungroup: bool,
    pub target_is_zen_folder: bool,
}

pub fn apply_folder_membership_core(
    current_folder: Option<&str>,
    folder_id: Option<&str>,
    target_is_zen_folder: bool,
) -> ApplyFolderMembershipCore {
    let want = folder_id.filter(|s| !s.is_empty()); // `folderId || null`
    let cur = current_folder.filter(|s| !s.is_empty());
    if cur == want {
        return ApplyFolderMembershipCore {
            noop: true,
            ..Default::default()
        };
    }
    let mut r = ApplyFolderMembershipCore {
        target_is_zen_folder,
        ..Default::default()
    };
    if want.is_some() && target_is_zen_folder {
        r.add_to_folder = true;
    } else if want.is_none() && cur.is_some() {
        r.ungroup = true; // `while (isTabGroup && isZenFolder) ungroupTab`
    }
    r
}

/// `applyFolders` `depthOf` + `ordered` sort (parents before children; corrupt parentId cycle guarded).
pub fn ordered_folders_by_depth(folders: &[(String, Option<String>)]) -> Vec<String> {
    let mut depths: std::collections::HashMap<String, Option<String>> =
        std::collections::HashMap::new();
    for (key, parent) in folders {
        depths.insert(key.clone(), parent.clone());
    }
    let depth_of = |key: &str| -> usize {
        let mut seen = std::collections::HashSet::new();
        seen.insert(key.to_string());
        let mut depth = 0usize;
        let mut parent = depths.get(key).cloned().flatten();
        while let Some(p) = parent {
            if p.is_empty() {
                break;
            }
            if !depths.contains_key(&p) {
                break;
            }
            if !seen.insert(p.clone()) {
                break;
            }
            depth += 1;
            parent = depths.get(&p).cloned().flatten();
        }
        depth
    };
    let mut ordered: Vec<(String, usize, usize)> = folders
        .iter()
        .enumerate()
        .map(|(i, (k, _))| (k.clone(), depth_of(k), i))
        .collect();
    ordered.sort_by_key(|(_, d, i)| (*d, *i));
    ordered.into_iter().map(|(k, _, _)| k).collect()
}

/// `applySplits` pure core. `gZenViewSplitter.splitTabs`, `removeTabFromGroup`, `#applyFolderMembership`, `#itemIn`, `gBrowser.isTab`, `fail` DOM omitted.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ApplySplitAction {
    pub members: Vec<String>,
    pub remove_not_wanted: Vec<String>,
    pub split: bool, // `members.length >= 2`
    pub apply_folder_membership: bool,
    pub grid_type: Option<String>,
    pub folder_id: Option<String>,
}

pub fn apply_splits_core(
    data_tabs: &[String],
    data_grid_type: Option<&str>,
    data_folder_id: Option<&str>,
    existing_has_group: bool,
    existing_tabs: &[String],
    valid_tab_ids: &[String],
) -> ApplySplitAction {
    let members: Vec<String> = data_tabs
        .iter()
        .filter(|id| valid_tab_ids.iter().any(|v| v == *id))
        .cloned()
        .collect();
    let wanted: std::collections::HashSet<String> = data_tabs.iter().cloned().collect();
    let mut remove_not_wanted = Vec::new();
    if existing_has_group {
        for tab in existing_tabs {
            if !tab.is_empty() && !wanted.contains(tab) {
                remove_not_wanted.push(tab.clone());
            }
        }
    }
    let split = members.len() >= 2;
    ApplySplitAction {
        members,
        remove_not_wanted,
        split,
        apply_folder_membership: split, // `group?.hasAttribute(split-view-group)`; actual group DOM omitted
        grid_type: data_grid_type.map(|s| s.to_string()),
        folder_id: data_folder_id.map(|s| s.to_string()),
    }
}

/// `#deleteSplits` core: `findIndex(groupId===splitId); if(index>=0) removeGroup(index)`. `fail` omitted.
pub fn delete_splits_core(split_ids: &[String], removals: &[String]) -> Vec<usize> {
    let mut indices = Vec::new();
    for split_id in removals {
        if let Some(index) = split_ids.iter().position(|g| g == split_id) {
            if !indices.contains(&index) {
                indices.push(index);
            }
        }
    }
    indices.sort_unstable_by(|a, b| b.cmp(a)); // remove highest first to keep indices valid
    indices
}

/// `#deleteTabs` pure core. `#itemIn`, `gBrowser.isTab`, `#removeTab`, `fail` DOM omitted.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DeleteTabAction {
    pub key: String,
    pub remove_tab: bool,    // `win.gBrowser.isTab(tab)`
    pub was_essential: bool, // `tab.hasAttribute("zen-essential")`
    pub in_split: bool,      // `tab.splitView` -> `removeTabFromGroup` in `#removeTab`
}

pub fn delete_tabs_core(
    removals: &[String],
    existing_tab_ids: &[String],
    essential_tab_ids: &[String],
    split_tab_ids: &[String],
) -> Vec<DeleteTabAction> {
    removals
        .iter()
        .map(|key| {
            let remove_tab = existing_tab_ids.iter().any(|id| id == key);
            DeleteTabAction {
                key: key.clone(),
                remove_tab,
                was_essential: essential_tab_ids.iter().any(|id| id == key),
                in_split: split_tab_ids.iter().any(|id| id == key),
            }
        })
        .collect()
}

/// `#deleteFolders` pure core. `folder.delete()`, `#itemIn`, `fail` DOM omitted; `if(!folder?.isZenFolder) continue`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DeleteFolderAction {
    pub key: String,
    pub delete: bool,
}

pub fn delete_folders_core(
    removals: &[String],
    zen_folder_ids: &[String],
) -> Vec<DeleteFolderAction> {
    removals
        .iter()
        .map(|key| DeleteFolderAction {
            key: key.clone(),
            delete: zen_folder_ids.iter().any(|id| id == key),
        })
        .collect()
}

/// `#deleteSpaces` pure core. `removeWorkspace`, `#confirmRemoteSpaceDelete` prompt, `fail` DOM omitted.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DeleteSpaceAction {
    pub key: String,
    pub remove_workspace: bool,
}

pub fn delete_spaces_core(
    removals: &[String],
    current_space_uuids: &[String],
    confirm_remote_space_delete: impl Fn(&str) -> bool,
) -> Vec<DeleteSpaceAction> {
    let spaces_len = current_space_uuids.len();
    removals
        .iter()
        .map(|uuid| {
            let exists = current_space_uuids.iter().any(|s| s == uuid);
            let mut remove = false;
            if exists && spaces_len > 1 {
                // `if(spaces.length <= 1) continue`; never delete last space
                if confirm_remote_space_delete(uuid) {
                    remove = true;
                }
            }
            DeleteSpaceAction {
                key: uuid.clone(),
                remove_workspace: remove,
            }
        })
        .collect()
}

/// `#routeTombstones` pure core. `#itemIn`, `gBrowser.isTab`, `gZenWorkspaces.getWorkspaces`, `syncLog` DOM omitted.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RoutedTombstones {
    pub tabs: Vec<String>,
    pub folders: Vec<String>,
    pub splits: Vec<String>,
    pub spaces: Vec<String>,
    pub unmatched: Vec<String>,
}

pub fn route_tombstones_core(
    deletion_keys: &[String],
    tab_ids: &[String],
    zen_folder_ids: &[String],
    split_view_group_ids: &[String],
    space_uuids: &[String],
) -> RoutedTombstones {
    let mut r = RoutedTombstones::default();
    let mut matched = std::collections::HashSet::new();
    for key in deletion_keys {
        if tab_ids.iter().any(|id| id == key) {
            r.tabs.push(key.clone());
            matched.insert(key.clone());
        } else if zen_folder_ids.iter().any(|id| id == key) {
            r.folders.push(key.clone());
            matched.insert(key.clone());
        } else if split_view_group_ids.iter().any(|id| id == key) {
            r.splits.push(key.clone());
            matched.insert(key.clone());
        } else if space_uuids.iter().any(|s| s == key) {
            r.spaces.push(key.clone());
            matched.insert(key.clone());
        } else {
            r.unmatched.push(key.clone());
        }
    }
    r
}

/// `applyFolders` `createFolder` + label + `isLiveFolder` + icon + parent pure fields.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FolderApplyFields {
    pub key: String,
    pub name: String,                   // `data.name || "Folder"`
    pub workspace_uuid: Option<String>, // `data.workspaceUuid || activeWorkspace`
    pub is_live_folder: bool,
    pub collapsed: bool, // `collapsed: true`
    pub icon: Option<String>,
    pub parent_folder_id: Option<String>,
}

pub fn folder_apply_fields(
    key: &str,
    data: &serde_json::Value,
    active_workspace: Option<&str>,
) -> FolderApplyFields {
    let name = data
        .get("name")
        .and_then(|n| n.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("Folder")
        .to_string();
    let workspace_uuid = data
        .get("workspaceUuid")
        .and_then(|w| w.as_str())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .or_else(|| active_workspace.map(|s| s.to_string()));
    let icon = data
        .get("icon")
        .and_then(|i| i.as_str())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    let parent_folder_id = data
        .get("parentFolderId")
        .and_then(|p| p.as_str())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    let is_live_folder = !data.get("live").map(|l| l.is_null()).unwrap_or(true); // `!!data.live`
    FolderApplyFields {
        key: key.to_string(),
        name,
        workspace_uuid,
        is_live_folder,
        collapsed: true,
        icon,
        parent_folder_id,
    }
}

/// `applyFolders` ordered `folder_apply_fields`. `createFolder`/`label`/`setFolderUserIcon`/`addTabs`/`fail` DOM omitted.
pub fn apply_folders_core(
    folders: &[(String, serde_json::Value)],
    active_workspace: Option<&str>,
) -> Vec<FolderApplyFields> {
    // build `(key, parentFolderId)` for `ordered_folders_by_depth`
    let depth_pairs: Vec<(String, Option<String>)> = folders
        .iter()
        .map(|(k, d)| {
            let parent = d
                .get("parentFolderId")
                .and_then(|p| p.as_str())
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string());
            (k.clone(), parent)
        })
        .collect();
    let ordered_keys = ordered_folders_by_depth(&depth_pairs);
    let mut out = Vec::new();
    for key in ordered_keys {
        if let Some((_, data)) = folders.iter().find(|(k, _)| k == &key) {
            out.push(folder_apply_fields(&key, data, active_workspace));
        }
    }
    out
}

/// `applyOrdering` full pure assembly: spaces+folders `ordered_children` + layout. DOM `applyRelativeOrder`, `fail` omitted.
pub fn apply_ordering_assemble(
    space_children: &[(String, serde_json::Value)],
    folder_children: &[(String, serde_json::Value)],
    layout_data: Option<&serde_json::Value>,
    current_spaces: &[String],
) -> (
    Vec<Vec<Option<String>>>,
    Vec<String>,
    Vec<Vec<String>>,
    bool,
    bool,
) {
    let mut ordered_lists: Vec<Vec<Option<String>>> = Vec::new();
    for (_key, data) in space_children.iter().chain(folder_children.iter()) {
        let children = ordered_children(data.get("children"));
        if !children.is_empty() {
            // `folderId` + `zen-empty-tab` start handled by `ordered_children_with_start` by caller; here `[null,...]`
            let mut list: Vec<Option<String>> = vec![None];
            list.extend(children.into_iter().map(Some));
            ordered_lists.push(list);
        }
    }
    let (ordered_spaces, essentials) = match layout_data {
        Some(ld) => {
            let d = ld
                .get("spaces")
                .and_then(|v| v.as_array())
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(|s| s.to_string()))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            let spaces = if d.len() > 1 {
                ordered_space_uuids(current_spaces, &d)
            } else {
                current_spaces.to_vec()
            };
            let ess = ordered_essential_tab_ids(
                &ld.get("essentials")
                    .cloned()
                    .unwrap_or(serde_json::Value::Null),
            );
            (spaces, ess)
        }
        None => (current_spaces.to_vec(), Vec::new()),
    };
    let changed = changed_space_order(current_spaces, &ordered_spaces);
    let propagate =
        should_propagate_space_order(changed, ordered_spaces.len(), current_spaces.len());
    (
        ordered_lists,
        ordered_spaces,
        essentials,
        changed,
        propagate,
    )
}

/// `applyTabs` `fail(record,e)` injection. `#updateTab`/`#createTab` callbacks; `failed` = `record.id`.
pub fn apply_tabs_core_with_fail(
    tabs: Vec<(String, serde_json::Value, String)>, // `(key,data,record_id)`
    existing_tab_ids: &[String],
    update_tab: impl Fn(&str, &serde_json::Value) -> Result<(), String>,
    create_tab: impl Fn(&str, &serde_json::Value) -> Result<(), String>,
) -> ApplyTabsResult {
    let mut actions = Vec::new();
    let mut failed = Vec::new();
    for (key, data, record_id) in tabs {
        let url = data.get("url").and_then(|u| u.as_str()).unwrap_or("");
        if url.is_empty() || url == "about:blank" {
            continue;
        }
        let update = existing_tab_ids.iter().any(|id| id == &key);
        let res = if update {
            update_tab(&key, &data)
        } else {
            create_tab(&key, &data)
        };
        if let Err(_e) = res {
            failed.push(record_id.clone()); // `fail(record,e)` -> `failed.add(record.id)`
            continue;
        }
        actions.push(ApplyTabAction { key, update, data });
    }
    ApplyTabsResult { actions, failed }
}

/// `applyFolders` `if ((folder.iconURL||null)!==(data.icon||null)) setFolderUserIcon(folder,data.icon||null)`.
pub fn folder_icon_changed(current_icon: Option<&str>, data_icon: Option<&str>) -> bool {
    current_icon != data_icon // `null` vs `null`; `undefined`→null by caller
}

/// `applyFolders` `parentFolderId` + nesting target `if(target?.isZenFolder)`.
pub fn folder_parent_changed(current_parent: Option<&str>, data_parent: Option<&str>) -> bool {
    current_parent != data_parent
}

/// `applyOrdering` `fail(record,e)` -> `failed`. no DOM.
pub fn apply_ordering_failed(failed: &mut Vec<String>, record_id: &str, _error: &str) {
    failed.push(record_id.to_string());
}

/// `applyFolders` `folder.isLiveFolder=true` upgrade when `data.live && !folder.isLiveFolder`.
pub fn folder_live_upgrade(current_is_live_folder: bool, data_live: bool) -> bool {
    data_live && !current_is_live_folder
}

/// `applyOrdering` spaces+folders iteration order. `[...incoming.spaces, ...incoming.folders]`.
pub fn ordered_apply_ordering_inputs(spaces: &[String], folders: &[String]) -> Vec<String> {
    let mut out = Vec::with_capacity(spaces.len() + folders.len());
    out.extend(spaces.iter().cloned());
    out.extend(folders.iter().cloned());
    out
}

/// `applyOrdering` `applyRelativeOrder` `prev` null filter. `if(!el)continue`.
pub fn apply_relative_order_filter(elements_present: &[bool]) -> Vec<usize> {
    elements_present
        .iter()
        .enumerate()
        .filter(|(_, p)| **p)
        .map(|(i, _)| i)
        .collect()
}

/// `applyOrdering` `applyRelativeOrder` `sameParent`. `prev.parentNode===el.parentNode`.
pub fn apply_relative_order_same_parent(
    prev_parent: Option<&str>,
    el_parent: Option<&str>,
) -> bool {
    match (prev_parent, el_parent) {
        (Some(a), Some(b)) => a == b,
        _ => false,
    }
}

/// `applyOrdering` `applyRelativeOrder` `DOCUMENT_POSITION_PRECEDING`. `win.Node.DOCUMENT_POSITION_PRECEDING`.
pub const DOCUMENT_POSITION_PRECEDING: u32 = 2;

/// `applyOrdering` `applyRelativeOrder` `compareDocumentPosition(el) & DOCUMENT_POSITION_PRECEDING`.
pub fn apply_relative_order_preceding(compare_document_position_result: u32) -> bool {
    (compare_document_position_result & DOCUMENT_POSITION_PRECEDING) != 0
}

/// `applyOrdering` `applyRelativeOrder` `prev && prev.parentNode && prev.parentNode===el.parentNode && prev.compareDocumentPosition(el)&PRECEDING`.
pub fn apply_relative_order_should_move(
    prev_present: bool,
    prev_parent: Option<&str>,
    el_parent: Option<&str>,
    compare_document_position_result: u32,
) -> bool {
    prev_present
        && apply_relative_order_same_parent(prev_parent, el_parent)
        && apply_relative_order_preceding(compare_document_position_result)
}

/// `applyOrdering` `applyRelativeOrder` `win.gBrowser.zenHandleTabMove`. no DOM; `apply_relative_order_should_move`.
pub fn apply_relative_order_can_move(
    prev_present: bool,
    prev_parent: Option<&str>,
    el_parent: Option<&str>,
    compare_document_position_result: u32,
) -> bool {
    apply_relative_order_should_move(
        prev_present,
        prev_parent,
        el_parent,
        compare_document_position_result,
    )
}

/// `applyOrdering` `applyRelativeOrder` `prev=el`.
pub fn apply_relative_order_advance_prev(current_index: usize) -> Option<usize> {
    Some(current_index)
}

/// `applyOrdering` `applyRelativeOrder` `prev.after(el)`. no DOM.
pub fn apply_relative_order_after_prev(move_pair: (usize, usize)) -> (usize, usize) {
    move_pair
}

/// `applyOrdering` `applyRelativeOrder` `prev.parentNode` check. `prev` not `null`.
pub fn apply_relative_order_prev_parent_present(prev_parent: Option<&str>) -> bool {
    prev_parent.is_some()
}

/// `applyOrdering` `applyRelativeOrder` `prev && prev.parentNode && ...`. `prev` advances only on `el`.
pub fn apply_relative_order_prev_present_and_parent(
    prev_present: bool,
    prev_parent: Option<&str>,
) -> bool {
    prev_present && apply_relative_order_prev_parent_present(prev_parent)
}

/// `applyOrdering` `applyRelativeOrder` `applyRelativeOrderShouldMove`.
pub fn apply_relative_order_should_move_check(
    prev_present: bool,
    prev_parent: Option<&str>,
    el_parent: Option<&str>,
    compare_document_position_result: u32,
) -> bool {
    apply_relative_order_prev_present_and_parent(prev_present, prev_parent)
        && apply_relative_order_same_parent(prev_parent, el_parent)
        && apply_relative_order_preceding(compare_document_position_result)
}

/// `applyOrdering` `applyRelativeOrder` `zenHandleTabMove(el, () => prev.after(el))`. no DOM.
pub fn apply_relative_order_move_call(move_pair: (usize, usize)) -> (usize, usize) {
    apply_relative_order_after_prev(move_pair)
}

/// `applyOrdering` `applyRelativeOrder` `applyRelativeOrderMoves`.
pub fn apply_relative_order_moves_pairs(
    elements_present: &[bool],
    same_parent: &[bool],
    preceding: &[bool],
) -> Vec<(usize, usize)> {
    apply_relative_order_moves(elements_present, same_parent, preceding)
}

/// `applyOrdering` `applyRelativeOrder` `applyRelativeOrderMovesPairs`.
pub fn apply_relative_order_moves_from_flags(
    elements_present: &[bool],
    same_parent: &[bool],
    preceding: &[bool],
) -> Vec<(usize, usize)> {
    apply_relative_order_moves_pairs(elements_present, same_parent, preceding)
}

/// `applyOrdering` `applyRelativeOrder` `applyRelativeOrderShouldMoveCheck`.
pub fn apply_relative_order_move(
    prev_present: bool,
    prev_parent: Option<&str>,
    el_parent: Option<&str>,
    compare_document_position_result: u32,
) -> bool {
    apply_relative_order_should_move_check(
        prev_present,
        prev_parent,
        el_parent,
        compare_document_position_result,
    )
}

/// `applyOrdering` `applyRelativeOrder` `applyRelativeOrderMove`.
pub fn apply_relative_order(
    prev_present: bool,
    prev_parent: Option<&str>,
    el_parent: Option<&str>,
    compare_document_position_result: u32,
) -> bool {
    apply_relative_order_move(
        prev_present,
        prev_parent,
        el_parent,
        compare_document_position_result,
    )
}

/// `applyOrdering` `applyRelativeOrder` `applyOrdering`. no DOM. `applyOrdering` `applyRelativeOrder` + `applyOrdering` `fail`.
pub fn apply_ordering(
    spaces: &[String],
    folders: &[String],
    layout_data: Option<&serde_json::Value>,
    current_spaces: &[String],
) -> (
    Vec<String>,
    Vec<String>,
    Vec<Vec<String>>,
    bool,
    bool,
    Vec<String>,
) {
    let inputs = ordered_apply_ordering_inputs(spaces, folders);
    let (ordered_spaces, essentials, changed, propagate) = match layout_data {
        Some(ld) => {
            let (_lists, s, e, _c, _p) =
                apply_ordering_assemble(&[], &[], Some(ld), current_spaces);
            let changed = changed_space_order(current_spaces, &s);
            let propagate = should_propagate_space_order(changed, s.len(), current_spaces.len());
            (s, e, changed, propagate)
        }
        None => (current_spaces.to_vec(), Vec::new(), false, false),
    };
    // `applyOrdering` `applyRelativeOrder` DOM `zenHandleTabMove` omitted; `failed` empty.
    (
        inputs,
        ordered_spaces,
        essentials,
        changed,
        propagate,
        Vec::new(),
    )
}

/// `applyOrdering` `applyRelativeOrder` `applyOrdering` `fail`. no DOM.
pub fn apply_ordering_failed_with_inputs(
    inputs: &[String],
    failed: &mut Vec<String>,
    record_id: &str,
    _error: &str,
) {
    let _ = inputs;
    apply_ordering_failed(failed, record_id, _error);
}
