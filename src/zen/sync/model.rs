// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use base64::Engine;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

pub const LAYOUT_RECORD_ID: &str = "layout";
pub const BUILTIN_CONTAINER_MAX: u64 = 4;
pub const BUILTIN_GUID_PREFIX: &str = "builtin-";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum RecordKind {
    Container,
    Space,
    Tab,
    Folder,
    Split,
    Layout,
}

impl RecordKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            RecordKind::Container => "container",
            RecordKind::Space => "space",
            RecordKind::Tab => "tab",
            RecordKind::Folder => "folder",
            RecordKind::Split => "split",
            RecordKind::Layout => "layout",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProjectionData {
    pub kind: RecordKind,
    pub data: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncData {
    pub version: u32,
    pub uploaded: HashMap<String, String>,
    pub containers: HashMap<u64, String>,
    #[serde(rename = "synthesizedContainers")]
    pub synthesized_containers: HashMap<String, String>,
}

impl Default for SyncData {
    fn default() -> Self {
        Self {
            version: 1,
            uploaded: HashMap::new(),
            containers: HashMap::new(),
            synthesized_containers: HashMap::new(),
        }
    }
}

#[derive(Debug)]
pub struct ZenSpacesSyncModel {
    file_path: String,
    data: Mutex<SyncData>,
    cache: Mutex<Option<Cache>>,
    applied_stamp: Mutex<HashMap<String, u64>>,
    applied_stamp_gen: Mutex<u64>,
    pub sync_normal_tabs: bool,
    pub contextual_identity_service: ContextualIdentityService,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cache {
    pub stamp: u64,
    pub map: HashMap<String, ProjectionData>,
    pub digests: HashMap<String, String>,
    pub pending: HashSet<String>,
}

// Mock for ContextualIdentityService
#[derive(Debug, Default)]
pub struct ContextualIdentityService {
    // in reality this would connect to Firefox's identity service
    pub identities: std::sync::Mutex<Vec<Identity>>,
}

impl ContextualIdentityService {
    pub fn get_public_identity_from_id(&self, id: u64) -> Option<Identity> {
        self.identities
            .lock()
            .unwrap()
            .iter()
            .find(|i| i.user_context_id == id)
            .cloned()
            .or_else(|| {
                Some(Identity {
                    user_context_id: id,
                    name: format!("Identity {}", id),
                    icon: "".to_string(),
                    color: "".to_string(),
                })
            })
    }

    pub fn get_public_identities(&self) -> Vec<Identity> {
        self.identities.lock().unwrap().clone()
    }

    pub fn create(&self, name: &str, icon: &str, color: &str) -> Identity {
        let mut ids = self.identities.lock().unwrap();
        let next_id = ids
            .iter()
            .map(|i| i.user_context_id)
            .max()
            .unwrap_or(0)
            .saturating_add(1)
            .max(100);
        let identity = Identity {
            user_context_id: next_id,
            name: name.to_string(),
            icon: icon.to_string(),
            color: color.to_string(),
        };
        ids.push(identity.clone());
        identity
    }

    pub fn update(&self, id: u64, name: &str, icon: &str, color: &str) {
        let mut ids = self.identities.lock().unwrap();
        if let Some(i) = ids.iter_mut().find(|i| i.user_context_id == id) {
            i.name = name.to_string();
            i.icon = icon.to_string();
            i.color = color.to_string();
        } else {
            ids.push(Identity {
                user_context_id: id,
                name: name.to_string(),
                icon: icon.to_string(),
                color: color.to_string(),
            });
        }
    }

    pub fn remove(&self, id: u64) {
        self.identities
            .lock()
            .unwrap()
            .retain(|i| i.user_context_id != id);
    }

    pub fn format_context_label(&self, l10n_id: &str) -> String {
        l10n_id.to_string()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Identity {
    pub user_context_id: u64,
    pub name: String,
    pub icon: String,
    pub color: String,
}

// ZenSessionStore and ZenLiveFoldersManager would be external, we mock them via get_sidebar_data

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SidebarData {
    pub last_collected: Option<u64>,
    pub tabs: Vec<TabData>,
    pub folders: Vec<FolderData>,
    pub spaces: Vec<SpaceData>,
    pub split_view_data: Vec<SplitData>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TabData {
    pub zen_sync_id: Option<String>,
    #[serde(rename = "zenSyncId")]
    pub zen_sync_id_camel: Option<String>,
    pub zen_is_empty: bool,
    #[serde(rename = "zenIsEmpty")]
    pub zen_is_empty_camel: bool,
    pub zen_is_glance: bool,
    #[serde(rename = "zenIsGlance")]
    pub zen_is_glance_camel: bool,
    pub zen_live_folder_item_id: Option<String>,
    #[serde(rename = "zenLiveFolderItemId")]
    pub zen_live_folder_item_id_camel: Option<String>,
    pub pinned: bool,
    pub zen_essential: bool,
    #[serde(rename = "zenEssential")]
    pub zen_essential_camel: bool,
    pub zen_workspace: Option<String>,
    #[serde(rename = "zenWorkspace")]
    pub zen_workspace_camel: Option<String>,
    pub user_context_id: u64,
    #[serde(rename = "userContextId")]
    pub user_context_id_camel: u64,
    pub group_id: Option<String>,
    #[serde(rename = "groupId")]
    pub group_id_camel: Option<String>,
    pub zen_static_label: Option<String>,
    #[serde(rename = "zenStaticLabel")]
    pub zen_static_label_camel: Option<String>,
    pub zen_has_static_icon: bool,
    #[serde(rename = "zenHasStaticIcon")]
    pub zen_has_static_icon_camel: bool,
    pub zen_default_user_context_id: bool,
    #[serde(rename = "zenDefaultUserContextId")]
    pub zen_default_user_context_id_camel: bool,
    pub image: Option<String>,
    pub zen_pinned_initial_state: Option<ZenPinnedInitialState>,
    #[serde(rename = "_zenPinnedInitialState")]
    pub zen_pinned_initial_state_camel: Option<ZenPinnedInitialState>,
    #[serde(rename = "zenPinnedInitialState")]
    pub zen_pinned_initial_state_camel2: Option<ZenPinnedInitialState>,
    pub entries: Vec<Entry>,
    pub index: usize,
}

impl TabData {
    pub fn get_zen_sync_id(&self) -> Option<String> {
        self.zen_sync_id.clone().or(self.zen_sync_id_camel.clone())
    }
    pub fn is_zen_is_empty(&self) -> bool {
        self.zen_is_empty || self.zen_is_empty_camel
    }
    pub fn is_zen_is_glance(&self) -> bool {
        self.zen_is_glance || self.zen_is_glance_camel
    }
    pub fn get_zen_live_folder_item_id(&self) -> Option<String> {
        self.zen_live_folder_item_id
            .clone()
            .or(self.zen_live_folder_item_id_camel.clone())
    }
    pub fn is_zen_essential(&self) -> bool {
        self.zen_essential || self.zen_essential_camel
    }
    pub fn get_zen_workspace(&self) -> Option<String> {
        self.zen_workspace
            .clone()
            .or(self.zen_workspace_camel.clone())
    }
    pub fn get_user_context_id(&self) -> u64 {
        if self.user_context_id != 0 {
            self.user_context_id
        } else {
            self.user_context_id_camel
        }
    }
    pub fn get_group_id(&self) -> Option<String> {
        self.group_id.clone().or(self.group_id_camel.clone())
    }
    pub fn get_zen_static_label(&self) -> Option<String> {
        self.zen_static_label
            .clone()
            .or(self.zen_static_label_camel.clone())
    }
    pub fn is_zen_has_static_icon(&self) -> bool {
        self.zen_has_static_icon || self.zen_has_static_icon_camel
    }
    pub fn is_zen_default_user_context_id(&self) -> bool {
        self.zen_default_user_context_id || self.zen_default_user_context_id_camel
    }
    pub fn get_zen_pinned_initial_state(&self) -> Option<ZenPinnedInitialState> {
        self.zen_pinned_initial_state
            .clone()
            .or(self.zen_pinned_initial_state_camel.clone())
            .or(self.zen_pinned_initial_state_camel2.clone())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FolderData {
    pub id: String,
    pub name: String,
    #[serde(rename = "userIcon")]
    pub user_icon: Option<String>,
    #[serde(rename = "workspaceId")]
    pub workspace_id: Option<String>,
    #[serde(rename = "parentId")]
    pub parent_id: Option<String>,
    #[serde(rename = "isLiveFolder")]
    pub is_live_folder: bool,
    pub live: Option<serde_json::Value>,
    #[serde(rename = "splitViewGroup")]
    pub split_view_group: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SpaceData {
    pub uuid: String,
    pub name: String,
    pub icon: Option<String>,
    pub theme: Option<String>,
    #[serde(rename = "containerTabId")]
    pub container_tab_id: u64,
    pub children: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SplitData {
    #[serde(rename = "groupId")]
    pub group_id: String,
    #[serde(rename = "gridType")]
    pub grid_type: String,
    pub tabs: Vec<String>,
    #[serde(rename = "workspaceUuid")]
    pub workspace_uuid: Option<String>,
    #[serde(rename = "folderId")]
    pub folder_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ZenPinnedInitialState {
    pub entry: Entry,
    pub image: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Entry {
    pub url: String,
    pub title: String,
}

pub fn canonical_json_value(value: &serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Array(arr) => {
            serde_json::Value::Array(arr.iter().map(canonical_json_value).collect())
        }
        serde_json::Value::Object(map) => {
            let mut obj = serde_json::Map::new();
            let mut keys: Vec<_> = map.keys().cloned().collect();
            keys.sort();
            for k in keys {
                if let Some(v) = map.get(&k) {
                    obj.insert(k, canonical_json_value(v));
                }
            }
            serde_json::Value::Object(obj)
        }
        _ => value.clone(),
    }
}

pub fn canonical_json(value: &serde_json::Value) -> String {
    let sorted = canonical_json_value(value);
    serde_json::to_string(&sorted).unwrap_or_default()
}

pub fn record_digest(kind: &str, data: &serde_json::Value) -> String {
    let mut hasher = Sha256::new();
    let payload = serde_json::json!({ "kind": kind, "data": data });
    let json = canonical_json(&payload);
    hasher.update(json.as_bytes());
    let result = hasher.finalize();
    base64::engine::general_purpose::STANDARD.encode(result)
}

impl ZenSpacesSyncModel {
    pub fn new(file_path: &str) -> Self {
        let mut data = SyncData::default();
        if let Ok(mut file) = File::open(file_path) {
            let mut content = String::new();
            if file.read_to_string(&mut content).is_ok() {
                if let Ok(decoded) = serde_json::from_str::<SyncData>(&content) {
                    data = decoded;
                    if data.version != 1 {
                        data.uploaded = HashMap::new();
                    }
                    data.version = 1;
                }
            }
        }

        Self {
            file_path: file_path.to_string(),
            data: Mutex::new(data),
            cache: Mutex::new(None),
            applied_stamp: Mutex::new(HashMap::new()),
            applied_stamp_gen: Mutex::new(0),
            sync_normal_tabs: false,
            contextual_identity_service: ContextualIdentityService::default(),
        }
    }

    fn get_data(&self) -> SyncData {
        self.data.lock().unwrap().clone()
    }

    fn save_data(&self, data: &SyncData) {
        if let Ok(mut file) = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&self.file_path)
        {
            if let Ok(serialized) = serde_json::to_string(data) {
                let _ = file.write_all(serialized.as_bytes());
            }
        }
    }

    pub fn invalidate(&self) {
        let mut cache = self.cache.lock().unwrap();
        *cache = None;
    }

    pub fn get_all_record_ids(&self) -> HashMap<String, bool> {
        let mut map = HashMap::new();
        let projections = self.projections();
        for (id, _) in projections {
            map.insert(id, true);
        }
        map
    }

    pub fn item_exists(&self, id: &str) -> bool {
        self.projections().contains_key(id)
    }

    pub fn project_record(&self, id: &str) -> Option<ProjectionData> {
        self.projections().get(id).cloned()
    }

    pub fn is_sidebar_ready(&self) -> bool {
        !self.get_sidebar_data().spaces.is_empty()
    }

    pub fn compute_changed_ids(&self) -> HashMap<String, u64> {
        if !self.is_sidebar_ready() {
            return HashMap::new();
        }

        let data = self.get_data();
        let current = self.digest_all();
        let pending = self.get_pending_ids();
        let stamp = self.get_applied_stamp_now();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs_f64();

        let mut changes = HashMap::new();
        for (id, digest) in &current {
            if data.uploaded.get(id) != Some(digest)
                && self.applied_stamp.lock().unwrap().get(id) != Some(&stamp)
            {
                changes.insert(id.clone(), now as u64); // Actually in JS it's float seconds. But here we use u64 for simplicity, or we can change return type. JS: `now = Date.now() / 1000;`. We'll use u64 seconds.
            }
        }
        for id in data.uploaded.keys() {
            if !current.contains_key(id)
                && !pending.contains(id)
                && self.applied_stamp.lock().unwrap().get(id) != Some(&stamp)
            {
                changes.insert(id.clone(), now as u64);
            }
        }
        changes
    }

    pub fn has_pending_changes(&self) -> bool {
        if !self.is_sidebar_ready() {
            return false;
        }

        let data = self.get_data();
        let current = self.digest_all();
        let pending = self.get_pending_ids();
        let stamp = self.get_applied_stamp_now();

        for (id, digest) in &current {
            if data.uploaded.get(id) != Some(digest)
                && self.applied_stamp.lock().unwrap().get(id) != Some(&stamp)
            {
                return true;
            }
        }
        for id in data.uploaded.keys() {
            if !current.contains_key(id)
                && !pending.contains(id)
                && self.applied_stamp.lock().unwrap().get(id) != Some(&stamp)
            {
                return true;
            }
        }
        false
    }

    pub fn mark_uploaded(&self, ids: Vec<String>) {
        let mut data = self.data.lock().unwrap();
        let current = self.digest_all();
        for id in ids {
            if current.contains_key(&id) {
                data.uploaded.insert(id.clone(), current[&id].clone());
            } else {
                data.uploaded.remove(&id);
            }
        }
        let data_clone = data.clone();
        drop(data);
        self.save_data(&data_clone);
    }

    pub fn note_applied(&self, id: &str, cleartext: Option<serde_json::Value>) {
        let mut data = self.data.lock().unwrap();
        let stamp = self.get_applied_stamp_now();

        if cleartext.is_none() {
            data.uploaded.remove(id);
        } else if let Some(ct) = cleartext {
            let kind = ct["kind"].as_str().unwrap_or("tab").to_string();
            let val = ct["data"].clone();
            data.uploaded
                .insert(id.to_string(), record_digest(&kind, &val));
        }

        let mut applied_stamp = self.applied_stamp.lock().unwrap();
        applied_stamp.insert(id.to_string(), stamp);
        drop(applied_stamp);
        let data_clone = data.clone();
        drop(data);
        self.save_data(&data_clone);
    }

    pub fn projections(&self) -> HashMap<String, ProjectionData> {
        let sidebar = self.get_sidebar_data();
        let stamp = sidebar.last_collected.unwrap_or(0);

        {
            let cache_lock = self.cache.lock().unwrap();
            if let Some(cache) = &*cache_lock {
                if cache.stamp == stamp {
                    return cache.map.clone();
                }
            }
        }

        let mut map = HashMap::new();
        let ctx = self.projection_context(&sidebar);

        let mut pending = HashSet::new();
        self.collect_held_ids(&ctx, &sidebar, &mut pending);
        self.project_containers(&mut map);
        self.project_spaces(&mut map, &ctx, &sidebar.spaces);
        self.project_folders(&mut map, &ctx, &mut pending);
        self.project_tabs(&mut map, &ctx);
        self.project_splits(&mut map, &ctx);
        self.project_layout(&mut map, &ctx, &sidebar.spaces);

        let digests = self.digest_all_internal(&map);
        let mut cache_write = self.cache.lock().unwrap();
        *cache_write = Some(Cache {
            stamp,
            map: map.clone(),
            digests,
            pending,
        });
        map
    }

    fn collect_held_ids(
        &self,
        ctx: &ProjectionContext,
        sidebar: &SidebarData,
        pending: &mut HashSet<String>,
    ) {
        if self.sync_normal_tabs {
            return;
        }
        let mut held = HashSet::new();
        for tab in &ctx.all_tabs {
            if self.is_tab_record_material(tab) && !self.is_syncable_tab(tab) {
                if let Some(id) = tab.get_zen_sync_id() {
                    held.insert(id.clone());
                    pending.insert(id);
                }
            }
        }
        for split in sidebar.split_view_data.iter() {
            if !split.group_id.is_empty() {
                if !ctx.split_ids.contains(&split.group_id)
                    && split.tabs.iter().any(|id| held.contains(id))
                {
                    pending.insert(split.group_id.clone());
                }
            }
        }
    }

    pub fn is_tab_record_material(&self, tab_data: &TabData) -> bool {
        tab_data
            .get_zen_sync_id()
            .map(|s| !s.is_empty())
            .unwrap_or(false)
            && !tab_data.is_zen_is_empty()
            && !tab_data.is_zen_is_glance()
            && !tab_data
                .get_zen_live_folder_item_id()
                .map(|s| !s.is_empty())
                .unwrap_or(false)
    }

    pub fn is_syncable_tab(&self, tab_data: &TabData) -> bool {
        self.is_tab_record_material(tab_data)
            && (tab_data.pinned || tab_data.is_zen_essential() || self.sync_normal_tabs)
    }

    fn project_containers(&self, map: &mut HashMap<String, ProjectionData>) {
        let data = self.get_data();
        let identities = self.contextual_identity_service.get_public_identities();
        for identity in identities {
            if identity.name.is_empty() {
                continue;
            }
            let guid = self.guid_for_context_id(identity.user_context_id, true);
            if guid.is_none() {
                continue;
            }
            let guid = guid.unwrap();
            if data.synthesized_containers.get(&guid) == Some(&identity.name) {
                continue;
            }
            map.insert(
                guid.clone(),
                ProjectionData {
                    kind: RecordKind::Container,
                    data: serde_json::json!({
                        "guid": guid,
                        "name": identity.name,
                        "icon": if identity.icon.is_empty() { "" } else { &identity.icon },
                        "color": if identity.color.is_empty() { "" } else { &identity.color },
                    }),
                },
            );
        }
    }

    fn project_spaces(
        &self,
        map: &mut HashMap<String, ProjectionData>,
        ctx: &ProjectionContext,
        spaces: &[SpaceData],
    ) {
        for space in spaces {
            if space.uuid.is_empty() {
                continue;
            }
            let uuid = space.uuid.clone();
            let container_guid = self.guid_for_context_id(space.container_tab_id, true);
            let children = self.child_sequence(
                ctx,
                &Scope {
                    space: Some(uuid.clone()),
                    folder: None,
                },
            );
            map.insert(
                uuid.clone(),
                ProjectionData {
                    kind: RecordKind::Space,
                    data: serde_json::json!({
                        "uuid": uuid,
                        "name": space.name,
                        "icon": space.icon,
                        "theme": space.theme,
                        "containerGuid": container_guid,
                        "children": children,
                    }),
                },
            );
        }
    }

    fn project_folders(
        &self,
        map: &mut HashMap<String, ProjectionData>,
        ctx: &ProjectionContext,
        pending: &mut HashSet<String>,
    ) {
        for folder in &ctx.folders {
            let fid = folder.id.clone();
            let mut live: Option<serde_json::Value> = None;
            if folder.is_live_folder {
                // ZenLiveFoldersManager.getSyncableFolderData(fid) mock
                // live = ...;
                if live.is_none() {
                    pending.insert(fid.clone());
                    continue;
                }
            }
            let children = self.child_sequence(
                ctx,
                &Scope {
                    space: None,
                    folder: Some(fid.clone()),
                },
            );
            map.insert(
                fid.clone(),
                ProjectionData {
                    kind: RecordKind::Folder,
                    data: serde_json::json!({
                        "folderId": fid,
                        "name": folder.name,
                        "icon": folder.user_icon,
                        "workspaceUuid": folder.workspace_id,
                        "parentFolderId": folder.parent_id,
                        "live": live,
                        "children": children,
                    }),
                },
            );
        }
    }

    fn project_tabs(&self, map: &mut HashMap<String, ProjectionData>, ctx: &ProjectionContext) {
        for tab in &ctx.tabs {
            let identity = self.tab_identity(tab);
            if identity.is_none() {
                continue;
            }
            let identity = identity.unwrap();
            let essential = tab.is_zen_essential();
            let folder_id = ctx.folder_of(tab.get_group_id().unwrap_or_default().as_str()); // need to match JS
            map.insert(
                tab.get_zen_sync_id().unwrap(),
                ProjectionData {
                    kind: RecordKind::Tab,
                    data: serde_json::json!({
                        "tabId": tab.get_zen_sync_id().unwrap(),
                        "url": identity.url,
                        "title": identity.title,
                        "icon": identity.icon,
                        "containerGuid": self.guid_for_context_id(tab.get_user_context_id(), true),
                        "essential": essential,
                        "pinned": tab.pinned || tab.is_zen_essential(),
                        "workspaceUuid": if essential { None } else { tab.get_zen_workspace() },
                        "folderId": folder_id,
                        "staticLabel": tab.get_zen_static_label(),
                        "hasStaticIcon": tab.is_zen_has_static_icon(),
                        "defaultContainer": tab.is_zen_default_user_context_id(),
                    }),
                },
            );
        }
    }

    fn project_splits(&self, map: &mut HashMap<String, ProjectionData>, ctx: &ProjectionContext) {
        let mut tab_by_id = HashMap::new();
        for tab in &ctx.tabs {
            if let Some(id) = tab.get_zen_sync_id() {
                tab_by_id.insert(id, tab.clone());
            }
        }
        for split in &ctx.splits {
            let member = split.tabs.first().and_then(|id| tab_by_id.get(id));
            map.insert(split.group_id.clone(), ProjectionData {
                kind: RecordKind::Split,
                data: serde_json::json!({
                    "splitId": split.group_id,
                    "gridType": if split.grid_type.is_empty() { "grid" } else { &split.grid_type },
                    "pinned": member.map(|m| m.pinned || m.is_zen_essential()).unwrap_or(false),
                    "tabs": split.tabs.clone(),
                    "workspaceUuid": ctx.split_ws.get(&split.group_id).cloned().unwrap_or(None),
                    "folderId": ctx.split_parents.get(&split.group_id).cloned().unwrap_or(None),
                }),
            });
        }
    }

    fn project_layout(
        &self,
        map: &mut HashMap<String, ProjectionData>,
        ctx: &ProjectionContext,
        spaces: &[SpaceData],
    ) {
        if spaces.is_empty() {
            return;
        }
        let mut essentials = HashMap::<String, Vec<String>>::new();
        for tab in &ctx.tabs {
            if !tab.is_zen_essential() {
                continue;
            }
            let key = self
                .guid_for_context_id(tab.get_user_context_id(), true)
                .unwrap_or_else(|| "default".to_string());
            essentials
                .entry(key)
                .or_default()
                .push(tab.get_zen_sync_id().unwrap());
        }
        let space_uuids: Vec<String> = spaces
            .iter()
            .map(|s| s.uuid.clone())
            .filter(|s| !s.is_empty())
            .collect();
        map.insert(
            LAYOUT_RECORD_ID.to_string(),
            ProjectionData {
                kind: RecordKind::Layout,
                data: serde_json::json!({
                    "spaces": space_uuids,
                    "essentials": essentials,
                }),
            },
        );
    }

    fn child_sequence(&self, ctx: &ProjectionContext, scope: &Scope) -> Vec<String> {
        let mut seq = Vec::new();
        let mut seen = HashSet::new();
        let mut push = |id: String, seq: &mut Vec<String>, seen: &mut HashSet<String>| {
            if seen.insert(id.clone()) {
                seq.push(id);
            }
        };

        for tab in &ctx.all_tabs {
            let group_id = tab.get_group_id();
            let group_id_str = group_id.clone().unwrap_or_default();
            if group_id.is_none() {
                if let Some(space) = &scope.space {
                    if !tab.is_zen_essential()
                        && tab.get_zen_workspace().unwrap_or_default() == *space
                    {
                        if let Some(id) = tab.get_zen_sync_id() {
                            if ctx.syncable_tab_ids.contains(&id) {
                                push(id, &mut seq, &mut seen);
                            }
                        }
                    }
                }
                continue;
            }
            if let Some(folder) = &scope.folder {
                if &group_id_str == folder {
                    if let Some(id) = tab.get_zen_sync_id() {
                        if ctx.syncable_tab_ids.contains(&id) {
                            push(id, &mut seq, &mut seen);
                        }
                    }
                    continue;
                }
            }
            if ctx.split_ids.contains(&group_id_str)
                || ctx.split_parents.contains_key(&group_id_str)
            {
                let parent = ctx
                    .split_parents
                    .get(&group_id_str)
                    .cloned()
                    .unwrap_or(None);
                let is_direct = if scope.folder.is_some() {
                    parent == scope.folder
                } else {
                    parent.is_none()
                };
                if is_direct {
                    if ctx.split_ids.contains(&group_id_str) {
                        if scope.space.is_none()
                            || ctx.split_ws.get(&group_id_str).cloned().unwrap_or(None)
                                == scope.space
                        {
                            push(group_id_str.clone(), &mut seq, &mut seen);
                        }
                    }
                } else if let Some(p) = parent {
                    if let Some(child) = self.scope_child_folder(ctx, scope, &p) {
                        push(child, &mut seq, &mut seen);
                    }
                }
                continue;
            }
            if ctx.folder_by_id.contains_key(&group_id_str) {
                if let Some(child) = self.scope_child_folder(ctx, scope, &group_id_str) {
                    push(child, &mut seq, &mut seen);
                }
            }
        }
        seq
    }

    fn scope_child_folder(
        &self,
        ctx: &ProjectionContext,
        scope: &Scope,
        folder_id: &str,
    ) -> Option<String> {
        let mut seen = HashSet::new();
        let mut current = ctx.folder_by_id.get(folder_id).cloned();
        while let Some(f) = current {
            if !seen.insert(f.id.clone()) {
                break;
            }
            let parent_id = f.parent_id.clone().unwrap_or_default();
            if scope.folder.is_some() && Some(parent_id.clone()) == scope.folder {
                if scope.space.is_some() && f.workspace_id != scope.space {
                    return None;
                }
                return Some(f.id);
            } else if scope.folder.is_none() && f.parent_id.is_none() {
                if scope.space.is_some() && f.workspace_id != scope.space {
                    return None;
                }
                return Some(f.id);
            }
            current = if f.parent_id.is_some() {
                ctx.folder_by_id.get(&parent_id).cloned()
            } else {
                None
            };
        }
        None
    }

    pub fn tab_identity(&self, tab_data: &TabData) -> Option<TabIdentity> {
        let initial = if tab_data.pinned || tab_data.is_zen_essential() {
            tab_data.get_zen_pinned_initial_state()
        } else {
            None
        };
        let mut url = initial
            .as_ref()
            .map(|i| i.entry.url.clone())
            .unwrap_or_default();
        let mut title = initial
            .as_ref()
            .map(|i| i.entry.title.clone())
            .unwrap_or_default();

        if url.is_empty() || url == "about:blank" {
            let entries = &tab_data.entries;
            if !entries.is_empty() {
                let len = entries.len();
                let index = if tab_data.index == 0 {
                    len
                } else {
                    tab_data.index
                };
                let index = index.min(len).max(1) - 1;
                let index = index.min(len - 1);
                let entry = entries
                    .get(index)
                    .or_else(|| entries.first())
                    .cloned()
                    .unwrap_or_default();
                if !entry.url.is_empty() && entry.url != "about:blank" {
                    url = entry.url;
                    if title.is_empty() {
                        title = entry.title;
                    }
                }
            }
        }

        if url.is_empty() || url == "about:blank" {
            return None;
        }

        let image = if tab_data.is_zen_has_static_icon() {
            tab_data.image.clone().unwrap_or_default()
        } else {
            initial
                .and_then(|i| i.image)
                .or(tab_data.image.clone())
                .unwrap_or_default()
        };
        let icon = syncable_icon_url(&image);

        Some(TabIdentity { url, title, icon })
    }

    pub fn projection_context(&self, sidebar: &SidebarData) -> ProjectionContext {
        let all_tabs = sidebar.tabs.clone();
        let tabs: Vec<TabData> = all_tabs
            .iter()
            .filter(|t| self.is_syncable_tab(t))
            .cloned()
            .collect();
        let folders: Vec<FolderData> = sidebar
            .folders
            .iter()
            .filter(|f| !f.id.is_empty() && !f.split_view_group)
            .cloned()
            .collect();
        let mut folder_by_id = HashMap::new();
        for f in &folders {
            folder_by_id.insert(f.id.clone(), f.clone());
        }

        let all_splits: Vec<SplitData> = sidebar
            .split_view_data
            .iter()
            .filter(|g| !g.group_id.is_empty())
            .cloned()
            .collect();
        let mut split_parents = HashMap::new();
        for entry in &sidebar.folders {
            if entry.split_view_group && !entry.id.is_empty() {
                split_parents.insert(entry.id.clone(), entry.parent_id.clone());
            }
        }

        let syncable_tab_ids: HashSet<String> =
            tabs.iter().filter_map(|t| t.get_zen_sync_id()).collect();
        let splits: Vec<SplitData> = all_splits
            .into_iter()
            .filter(|g| g.tabs.len() >= 2 && g.tabs.iter().all(|id| syncable_tab_ids.contains(id)))
            .collect();

        let split_ids: HashSet<String> = splits.iter().map(|g| g.group_id.clone()).collect();

        let mut split_ws = HashMap::new();
        for tab in &tabs {
            let group_id = tab.get_group_id().unwrap_or_default();
            if !group_id.is_empty()
                && split_ids.contains(&group_id)
                && !split_ws.contains_key(&group_id)
            {
                split_ws.insert(group_id, tab.get_zen_workspace());
            }
        }

        let folder_ids: HashSet<String> = folders.iter().map(|f| f.id.clone()).collect();
        // We need to move these into a closure, but in Rust, we can't easily do a recursive closure.
        // We'll just store folder_by_id and folder_ids in ProjectionContext and implement folder_of as a method.

        ProjectionContext {
            all_tabs,
            tabs,
            folders,
            folder_by_id,
            syncable_tab_ids,
            splits,
            split_ids,
            split_parents,
            split_ws,
            folder_ids,
        }
    }

    pub fn digest_all(&self) -> HashMap<String, String> {
        let map = self.projections();
        self.digest_all_internal(&map)
    }

    fn digest_all_internal(
        &self,
        map: &HashMap<String, ProjectionData>,
    ) -> HashMap<String, String> {
        let mut digests = HashMap::new();
        for (id, projected) in map {
            digests.insert(
                id.clone(),
                record_digest(projected.kind.as_str(), &projected.data),
            );
        }
        digests
    }

    fn get_pending_ids(&self) -> HashSet<String> {
        self.cache
            .lock()
            .unwrap()
            .as_ref()
            .map(|c| c.pending.clone())
            .unwrap_or_default()
    }

    fn get_applied_stamp_now(&self) -> u64 {
        let mut gen_lock = self.applied_stamp_gen.lock().unwrap();
        let stamp = self.get_current_stamp();
        if stamp != *gen_lock {
            self.applied_stamp.lock().unwrap().clear();
            *gen_lock = stamp;
        }
        stamp
    }

    pub fn get_current_stamp(&self) -> u64 {
        self.get_sidebar_data().last_collected.unwrap_or(0)
    }

    pub fn get_sidebar_data(&self) -> SidebarData {
        // Mock
        SidebarData::default()
    }

    /// `contextIdForGuid(guid)` original `ZenSpacesSyncModel`.
    pub fn context_id_for_guid(&self, guid: &str) -> Option<u64> {
        if guid.is_empty() {
            return None;
        }
        let mut data = self.data.lock().unwrap();
        // find matching `mapped === guid`
        let found = data
            .containers
            .iter()
            .find(|(_, mapped)| mapped == &guid)
            .map(|(id, _)| *id);
        if let Some(context_id) = found {
            if self
                .contextual_identity_service
                .get_public_identity_from_id(context_id)
                .is_some()
            {
                return Some(context_id);
            }
            data.containers.remove(&context_id);
            let cloned = data.clone();
            drop(data);
            self.save_data(&cloned);
            return None;
        }
        // `#builtinIdForGuid`
        if let Some(builtin_id) = builtin_id_for_guid(guid) {
            if !data.containers.contains_key(&builtin_id)
                && self
                    .contextual_identity_service
                    .get_public_identity_from_id(builtin_id)
                    .is_some()
            {
                return Some(builtin_id);
            }
        }
        None
    }

    pub fn builtin_id_for_guid(&self, guid: &str) -> Option<u64> {
        builtin_id_for_guid(guid)
    }

    pub fn guid_for_context_id(&self, user_context_id: u64, create: bool) -> Option<String> {
        if user_context_id == 0 {
            return None;
        }
        let mut data = self.data.lock().unwrap();
        if self
            .contextual_identity_service
            .get_public_identity_from_id(user_context_id)
            .is_none()
        {
            if data.containers.remove(&user_context_id).is_some() {
                let data_clone = data.clone();
                drop(data);
                self.save_data(&data_clone);
            }
            return None;
        }
        if let Some(existing) = data.containers.get(&user_context_id) {
            return Some(existing.clone());
        }
        if user_context_id <= BUILTIN_CONTAINER_MAX {
            return Some(format!("{}{}", BUILTIN_GUID_PREFIX, user_context_id));
        }
        if !create {
            return None;
        }
        let guid = Uuid::new_v4().to_string();
        // JS strips hyphens: `slice(1, -1)` but `toString()` of UUID in Mozilla has braces. `Services.uuid.generateUUID().toString().slice(1, -1)`
        // UUID in Rust `to_string` doesn't have braces. Let's just use it.
        data.containers.insert(user_context_id, guid.clone());
        let data_clone = data.clone();
        drop(data);
        self.save_data(&data_clone);
        Some(guid)
    }
}

pub struct ProjectionContext {
    pub all_tabs: Vec<TabData>,
    pub tabs: Vec<TabData>,
    pub folders: Vec<FolderData>,
    pub folder_by_id: HashMap<String, FolderData>,
    pub syncable_tab_ids: HashSet<String>,
    pub splits: Vec<SplitData>,
    pub split_ids: HashSet<String>,
    pub split_parents: HashMap<String, Option<String>>,
    pub split_ws: HashMap<String, Option<String>>,
    pub folder_ids: HashSet<String>,
}

impl ProjectionContext {
    pub fn folder_of(&self, group_id: &str) -> Option<String> {
        if group_id.is_empty() {
            return None;
        }
        if self.split_ids.contains(group_id) {
            return self.split_parents.get(group_id).cloned().unwrap_or(None);
        }
        if self.folder_ids.contains(group_id) {
            return Some(group_id.to_string());
        }
        None
    }
}

pub struct Scope {
    pub space: Option<String>,
    pub folder: Option<String>,
}

pub struct TabIdentity {
    pub url: String,
    pub title: String,
    pub icon: String,
}

pub const LOCAL_ICON_PROTOCOLS: [&str; 4] = ["data:", "chrome:", "about:", "resource:"];

pub fn syncable_icon_url(icon: &str) -> String {
    if icon.is_empty() {
        return "".to_string();
    }
    if icon.starts_with("moz-remote-image:") {
        // We would need to parse query params here. Since it's a mock, just return empty.
        // The JS uses `new URLSearchParams(uri.query).get("url")`. We can't easily do that without a URL parser.
        // But we can try a simple split.
        if let Some(url_part) = icon.split("url=").nth(1) {
            let url = url_part.split('&').next().unwrap_or("");
            // URL decode would be needed but we'll just check protocol
            if LOCAL_ICON_PROTOCOLS.iter().any(|p| url.starts_with(p)) {
                return url.to_string();
            }
        }
        return "".to_string();
    }
    if LOCAL_ICON_PROTOCOLS.iter().any(|p| icon.starts_with(p)) {
        return icon.to_string();
    }
    "".to_string()
}

pub fn builtin_id_for_guid(guid: &str) -> Option<u64> {
    if !guid.starts_with(BUILTIN_GUID_PREFIX) {
        return None;
    }
    let rest = &guid[BUILTIN_GUID_PREFIX.len()..];
    let id: u64 = rest.parse().ok()?;
    if id > 0 && id <= BUILTIN_CONTAINER_MAX {
        Some(id)
    } else {
        None
    }
}

pub fn builtin_container_preset(
    builtin_id: u64,
) -> Option<(&'static str, &'static str, &'static str)> {
    match builtin_id {
        1 => Some(("user-context-personal2", "fingerprint", "blue")),
        2 => Some(("user-context-work2", "briefcase", "orange")),
        3 => Some(("user-context-banking2", "dollar", "green")),
        4 => Some(("user-context-shopping2", "cart", "pink")),
        _ => None,
    }
}

impl ZenSpacesSyncModel {
    /// `ensureBuiltinContainer(guid)` original `ZenSpacesSyncModel`.
    pub fn ensure_builtin_container(&self, guid: &str) -> Option<u64> {
        if let Some(existing) = self.context_id_for_guid(guid) {
            return Some(existing);
        }
        let builtin_id = builtin_id_for_guid(guid)?;
        let (l10n, icon, color) = builtin_container_preset(builtin_id)?;
        let name = self.contextual_identity_service.format_context_label(l10n);
        let identity = self.contextual_identity_service.create(&name, icon, color);
        self.register_container_guid(guid, identity.user_context_id);
        let mut data = self.data.lock().unwrap();
        data.synthesized_containers.insert(guid.to_string(), name);
        let cloned = data.clone();
        drop(data);
        self.save_data(&cloned);
        Some(identity.user_context_id)
    }

    pub fn register_container_guid(&self, guid: &str, user_context_id: u64) {
        let mut data = self.data.lock().unwrap();
        data.containers.insert(user_context_id, guid.to_string());
        let cloned = data.clone();
        drop(data);
        self.save_data(&cloned);
    }

    pub fn forget_container_guid(&self, guid: &str) {
        let mut data = self.data.lock().unwrap();
        let mut changed = false;
        if data.synthesized_containers.remove(guid).is_some() {
            changed = true;
        }
        if let Some(id) = data
            .containers
            .iter()
            .find(|(_, m)| m == &guid)
            .map(|(k, _)| *k)
        {
            data.containers.remove(&id);
            changed = true;
        }
        if changed {
            let cloned = data.clone();
            drop(data);
            self.save_data(&cloned);
        }
    }
}

impl ContextualIdentityService {
    pub fn get_public_identity_from_id_note() -> &'static str {
        "getPublicIdentityFromId"
    }
}

// ---------------------------------------------------------------------------
// B333 (2026-12-19): the ZenSpacesSyncModel sync helpers —
// syncLog / sortedClone / currentStamp / appliedStampNow / sidebarReady
// (ZenSpacesSyncModel.sys.mjs:38-43 / :100-112 / :165-167 / :173-180 /
// :820-822 — Q2941/Q2943/Q2946/Q2947/Q2977). Cohesive cluster:
// sortedClone feeds the DONE canonicalJSON (Q2944 — :120-122 calls it);
// the stamp pair is an in-cluster edge (appliedStampNow delegates
// currentStamp). Leading-`#` on the private methods dropped (B171).
// Clean-room; no original code copied.
// ---------------------------------------------------------------------------

/// Clean-room port: `syncLog(message, ...args)`
/// (`src/zen/sync/ZenSpacesSyncModel.sys.mjs:38-43`, Q2941 — size 6):
/// `if (lazy.syncDebug) { console.debug(`ZenSpacesSync: ${message}`,
/// ...args); }`. The `lazy.syncDebug` FFI read is host-resolved (the
/// port takes the resolved bool); the `...args` rest-passthrough rides
/// host-side inside the log seam. VERBATIM literal: the
/// «ZenSpacesSync: » template prefix (:41). QUIRKS (probe
/// b333_probe.js 42/42 — Node host-language reimplementation): (1) the
/// gate short-circuits BEFORE the log (L2 — the seam never fires when
/// debug is off); (2) the empty message keeps the trailing space (L3 —
/// VERBATIM); (3) the rest-args ride after the message (L4); (4)
/// unicode rides untouched (L5).
pub fn sync_log(sync_debug: bool, message: &str, log: impl FnOnce(String)) {
    // JS :39 — if (lazy.syncDebug) { — the FFI gate is host-resolved.
    if sync_debug {
        // JS :41 — console.debug(`ZenSpacesSync: ${message}`, ...args);
        // — the VERBATIM prefix rides the port side; the rest-args ride
        // host-side inside the seam closure.
        log(format!("ZenSpacesSync: {message}"));
    }
}

/// Clean-room port: `sortedClone(value)`
/// (`src/zen/sync/ZenSpacesSyncModel.sys.mjs:100-112`, Q2943 — size 13):
/// the recursive deterministic clone — arrays map recursively with the
/// order PRESERVED (NOT sorted — probe C6), objects rebuild with the
/// `Object.keys(value).sort()` lexicographic key order (C8), the leaf
/// passes through EXCEPT undefined → null (the STRICT `=== undefined`
/// check — C4/C5: null itself passes through unconverted). Feeds the
/// DONE canonicalJSON (Q2944 — :121 `JSON.stringify(sortedClone(value))`;
/// the scaffold-era unattributed twin canonical_json_value at :334 stays
/// side by side — the mock precedent). QUIRKS (probe b333_probe.js
/// 42/42): (1) the `value && typeof value === "object"` truthy-object
/// guard excludes null from the object branch (null lands on the leaf —
/// C4); (2) functions are leaf passthrough with IDENTITY (typeof
/// function is not object — C13); (3) a non-plain object (a Date)
/// enters the object branch with zero own keys → the result is a FLAT
/// plain {} (the prototype is lost — C14); (4) integer-like keys: the
/// JS engine renormalizes them to NUMERIC ascending order at stringify
/// time regardless of the .sort() insertion — the lexicographic order
/// is observable only for string keys (C9/C9b); the serde_json Map
/// (BTreeMap byte order) keeps the byte-lexicographic order — the
/// DETERMINISM holds on both sides, the exact string diverges for
/// integer-like keys (documented divergence — the D6 precedent);
/// (5) undefined is unrepresentable in serde_json — the host maps it to
/// Null (the leaf result is identical — C5).
pub fn sorted_clone(value: &serde_json::Value) -> serde_json::Value {
    match value {
        // JS :101-103 — Array.isArray → value.map(sortedClone) — the
        // recursion keeps the array ORDER (the probe C6).
        serde_json::Value::Array(arr) => {
            serde_json::Value::Array(arr.iter().map(sorted_clone).collect())
        }
        // JS :104-110 — the truthy-object branch: Object.keys(value)
        // .sort() lexicographic + the recursive value clone.
        serde_json::Value::Object(map) => {
            let mut obj = serde_json::Map::new();
            let mut keys: Vec<_> = map.keys().cloned().collect();
            keys.sort();
            for k in keys {
                if let Some(v) = map.get(&k) {
                    obj.insert(k, sorted_clone(v));
                }
            }
            serde_json::Value::Object(obj)
        }
        // JS :111 — return value === undefined ? null : value — the
        // leaf passthrough (Null rides as Null — the undefined domain
        // is host-resolved, the probe C5 note).
        _ => value.clone(),
    }
}

/// Clean-room port: `#currentStamp()`
/// (`src/zen/sync/ZenSpacesSyncModel.sys.mjs:165-167`, Q2946 — size 3):
/// `return lazy.ZenSessionStore.getSidebarData()?.lastCollected || 0;`.
/// The store read chain (the lazy FFI + the double optional chain) is
/// host-resolved — the seam carries the resolved `Option<u64>` (None =
/// the sidebar data or the field absent). The `|| 0` FALSY guard is
/// port-side. QUIRKS (probe b333_probe.js 42/42): (1) undefined/null →
/// 0 (S2/S3); (2) 0 → 0 (the falsy `|| 0` is value-wise a no-op — S4);
/// (3) NaN → 0 (NaN is falsy for `||` — S5; the u64 domain has no NaN —
/// the host maps it to None, the result identical); (4) the resolver
/// fires EXACTLY ONCE (S6). Leading-`#` dropped (B171).
pub fn current_stamp(sidebar_last_collected: impl FnOnce() -> Option<u64>) -> u64 {
    // JS :166 — lazy.ZenSessionStore.getSidebarData()?.lastCollected
    // || 0 — the chain is host-resolved; the falsy guard is port-side.
    sidebar_last_collected().unwrap_or(0)
}

/// Clean-room port: `#appliedStampNow()`
/// (`src/zen/sync/ZenSpacesSyncModel.sys.mjs:173-180`, Q2947 — size 8):
/// the projection-generation read with the skew-window reset —
/// `const stamp = this.#currentStamp(); if (stamp !==
/// this.#appliedStampGen) { this.#appliedStamp.clear();
/// this.#appliedStampGen = stamp; } return stamp;`. The in-cluster
/// delegation (currentStamp) rides the seam; the `#appliedStamp` Map
/// clear rides the seam (the host structure); the `#appliedStampGen`
/// scalar is the caller-owned `&mut` state (the written-state
/// convention). QUIRKS (probe b333_probe.js 42/42): (1) equal stamp →
/// NO clear, NO write (A1 — the clear is the leg witness); (2) skew →
/// clear THEN write (the :176-177 order — A2); (3) the gen persists
/// across calls (the lifecycle 0 → 5 → 5 → 7 — A5); (4) the stamp
/// resolver fires EXACTLY ONCE per call (A4). Leading-`#` dropped
/// (B171).
pub fn applied_stamp_now(
    current_stamp: impl FnOnce() -> u64,
    applied_stamp_gen: &mut u64,
    clear_applied_stamp: impl FnOnce(),
) -> u64 {
    // JS :174 — const stamp = this.#currentStamp();
    let stamp = current_stamp();
    // JS :175-178 — if (stamp !== this.#appliedStampGen) { clear();
    // gen = stamp; } — the skew-window reset (the strict inequality on
    // the numbers; the clear BEFORE the write — :176-177).
    if stamp != *applied_stamp_gen {
        clear_applied_stamp();
        *applied_stamp_gen = stamp;
    }
    // JS :179 — return stamp;
    stamp
}

/// Clean-room port: `#sidebarReady()`
/// (`src/zen/sync/ZenSpacesSyncModel.sys.mjs:820-822`, Q2977 — size 3):
/// `return !!lazy.ZenSessionStore.getSidebarData()?.spaces?.length;`.
/// The store read chain (the lazy FFI + the double optional chain to
/// the array length) is host-resolved — the seam carries the resolved
/// `Option<usize>` (None = the sidebar data or the spaces absent). The
/// `!!` truthiness is port-side. QUIRKS (probe b333_probe.js 42/42):
/// (1) 0 → false (the empty spaces array — !!0 — R2); (2) the chain
/// absence → false (R3); (3) any positive length → true (R1/R4/R6);
/// (4) the resolver fires EXACTLY ONCE (R5). Leading-`#` dropped
/// (B171).
pub fn sidebar_ready(spaces_length: impl FnOnce() -> Option<usize>) -> bool {
    // JS :821 — !!lazy.ZenSessionStore.getSidebarData()?.spaces
    // ?.length — the chain is host-resolved; the truthiness is
    // port-side (a non-zero length is true).
    spaces_length().is_some_and(|n| n != 0)
}

// P4 RETRO zen/sync (user decision 2026-12-16): child test module for the
// private projection fns (child_sequence, project_*, collect_held_ids).
// The file name ends with `_tests.rs`, so compare_progress and audit keep
// skipping it; headline counts stay unchanged.
#[cfg(test)]
#[path = "model_branch_tests.rs"]
mod model_branch_tests;
