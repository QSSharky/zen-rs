// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

// P4 RETRO zen/sync: per-branch tests for the private projection helpers
// (child_sequence, project_*, collect_held_ids). This module is a child of
// `model` (wired from model.rs with #[path]), so it can reach private items.
// The file name ends with `_tests.rs`, so compare_progress and audit skip it
// and headline counts stay unchanged.

use super::*;
use serde_json::json;
use std::collections::{HashMap, HashSet};

fn model() -> ZenSpacesSyncModel {
    ZenSpacesSyncModel::new("")
}

fn tab(id: &str) -> TabData {
    TabData {
        zen_sync_id: Some(id.to_string()),
        ..Default::default()
    }
}

fn identity(id: u64, name: &str, icon: &str, color: &str) -> Identity {
    Identity {
        user_context_id: id,
        name: name.to_string(),
        icon: icon.to_string(),
        color: color.to_string(),
    }
}

fn empty_ctx() -> ProjectionContext {
    ProjectionContext {
        all_tabs: Vec::new(),
        tabs: Vec::new(),
        folders: Vec::new(),
        folder_by_id: HashMap::new(),
        syncable_tab_ids: HashSet::new(),
        splits: Vec::new(),
        split_ids: HashSet::new(),
        split_parents: HashMap::new(),
        split_ws: HashMap::new(),
        folder_ids: HashSet::new(),
    }
}

fn scope(space: Option<&str>, folder: Option<&str>) -> Scope {
    Scope {
        space: space.map(|s| s.to_string()),
        folder: folder.map(|f| f.to_string()),
    }
}

// ---- child_sequence (:820): space-scope branch family ----

// Branch: no group_id + space scope + workspace match + syncable id -> push.
#[test]
fn branch_child_sequence_space_scope_match() {
    let m = model();
    let mut ctx = empty_ctx();
    let mut t = tab("t1");
    t.zen_workspace = Some("w1".to_string());
    ctx.all_tabs.push(t.clone());
    ctx.syncable_tab_ids.insert("t1".to_string());
    let seq = m.child_sequence(&ctx, &scope(Some("w1"), None));
    assert_eq!(seq, vec!["t1".to_string()]);
}

// Branch: workspace mismatch -> skipped.
#[test]
fn branch_child_sequence_space_scope_other_workspace() {
    let m = model();
    let mut ctx = empty_ctx();
    let mut t = tab("t1");
    t.zen_workspace = Some("w2".to_string());
    ctx.all_tabs.push(t);
    ctx.syncable_tab_ids.insert("t1".to_string());
    let seq = m.child_sequence(&ctx, &scope(Some("w1"), None));
    assert!(seq.is_empty());
}

// Branch: id not in syncable_tab_ids -> skipped.
#[test]
fn branch_child_sequence_space_scope_not_syncable() {
    let m = model();
    let mut ctx = empty_ctx();
    let mut t = tab("t1");
    t.zen_workspace = Some("w1".to_string());
    ctx.all_tabs.push(t);
    let seq = m.child_sequence(&ctx, &scope(Some("w1"), None));
    assert!(seq.is_empty());
}

// Branch: no sync id -> nothing to push (inner `if let Some(id)` guard).
#[test]
fn branch_child_sequence_space_scope_no_sync_id() {
    let m = model();
    let mut ctx = empty_ctx();
    let t = TabData {
        zen_workspace: Some("w1".to_string()),
        ..Default::default()
    };
    ctx.all_tabs.push(t);
    let seq = m.child_sequence(&ctx, &scope(Some("w1"), None));
    assert!(seq.is_empty());
}

// Branch: essential tabs are excluded from the space-scope walk.
#[test]
fn branch_child_sequence_space_scope_essential_skipped() {
    let m = model();
    let mut ctx = empty_ctx();
    let mut t = tab("t1");
    t.zen_workspace = Some("w1".to_string());
    t.zen_essential = true;
    ctx.all_tabs.push(t);
    ctx.syncable_tab_ids.insert("t1".to_string());
    let seq = m.child_sequence(&ctx, &scope(Some("w1"), None));
    assert!(seq.is_empty());
}

// ---- child_sequence: folder-scope and group branches ----

// Branch: group_id equals the scope folder and the tab is syncable -> push.
#[test]
fn branch_child_sequence_folder_scope_group_match() {
    let m = model();
    let mut ctx = empty_ctx();
    let mut t = tab("t1");
    t.group_id = Some("f1".to_string());
    ctx.all_tabs.push(t);
    ctx.syncable_tab_ids.insert("t1".to_string());
    let seq = m.child_sequence(&ctx, &scope(None, Some("f1")));
    assert_eq!(seq, vec!["t1".to_string()]);
}

// Branch: group_id differs from the scope folder and is not a split or a
// folder -> nothing pushed.
#[test]
fn branch_child_sequence_folder_scope_group_mismatch() {
    let m = model();
    let mut ctx = empty_ctx();
    let mut t = tab("t1");
    t.group_id = Some("f2".to_string());
    ctx.all_tabs.push(t);
    ctx.syncable_tab_ids.insert("t1".to_string());
    let seq = m.child_sequence(&ctx, &scope(None, Some("f1")));
    assert!(seq.is_empty());
}

// Branch: no group_id with a folder-only scope -> `if let Some(space)` fails,
// the tab is skipped by `continue`.
#[test]
fn branch_child_sequence_no_group_folder_scope_skipped() {
    let m = model();
    let mut ctx = empty_ctx();
    let mut t = tab("t1");
    t.zen_workspace = Some("w1".to_string());
    ctx.all_tabs.push(t);
    ctx.syncable_tab_ids.insert("t1".to_string());
    let seq = m.child_sequence(&ctx, &scope(None, Some("f1")));
    assert!(seq.is_empty());
}

// ---- child_sequence: split branches ----

// Branch: split group with a top-level parent (None) under a scope with no
// folder -> direct -> the group id itself is pushed.
#[test]
fn branch_child_sequence_split_direct_no_folder_scope() {
    let m = model();
    let mut ctx = empty_ctx();
    let mut t = tab("ignored");
    t.group_id = Some("g1".to_string());
    ctx.all_tabs.push(t);
    ctx.split_ids.insert("g1".to_string());
    let seq = m.child_sequence(&ctx, &scope(None, None));
    assert_eq!(seq, vec!["g1".to_string()]);
}

// Branch: split group directly under a space scope when split_ws matches.
#[test]
fn branch_child_sequence_split_direct_space_match() {
    let m = model();
    let mut ctx = empty_ctx();
    let mut t = tab("ignored");
    t.group_id = Some("g1".to_string());
    ctx.all_tabs.push(t);
    ctx.split_ids.insert("g1".to_string());
    ctx.split_ws
        .insert("g1".to_string(), Some("w1".to_string()));
    let seq = m.child_sequence(&ctx, &scope(Some("w1"), None));
    assert_eq!(seq, vec!["g1".to_string()]);
}

// Branch: split workspace mismatch against the space scope -> not pushed.
#[test]
fn branch_child_sequence_split_ws_mismatch() {
    let m = model();
    let mut ctx = empty_ctx();
    let mut t = tab("ignored");
    t.group_id = Some("g1".to_string());
    ctx.all_tabs.push(t);
    ctx.split_ids.insert("g1".to_string());
    ctx.split_ws
        .insert("g1".to_string(), Some("other".to_string()));
    let seq = m.child_sequence(&ctx, &scope(Some("w1"), None));
    assert!(seq.is_empty());
}

// Branch: indirect split (parent differs from the scope folder) -> the
// scope_child_folder walk pushes the child folder id.
#[test]
fn branch_child_sequence_split_indirect_child_folder() {
    let m = model();
    let mut ctx = empty_ctx();
    let mut t = tab("ignored");
    t.group_id = Some("g1".to_string());
    ctx.all_tabs.push(t);
    ctx.split_parents
        .insert("g1".to_string(), Some("f1".to_string()));
    let f1 = FolderData {
        id: "f1".to_string(),
        parent_id: Some("f0".to_string()),
        ..Default::default()
    };
    ctx.folder_by_id.insert("f1".to_string(), f1);
    let seq = m.child_sequence(&ctx, &scope(None, Some("f0")));
    assert_eq!(seq, vec!["f1".to_string()]);
}

// Branch: group_id resolves through folder_by_id (top-level folder child).
#[test]
fn branch_child_sequence_folder_by_id_child() {
    let m = model();
    let mut ctx = empty_ctx();
    let mut t = tab("ignored");
    t.group_id = Some("f2".to_string());
    ctx.all_tabs.push(t);
    let f2 = FolderData {
        id: "f2".to_string(),
        parent_id: None,
        ..Default::default()
    };
    ctx.folder_by_id.insert("f2".to_string(), f2);
    let seq = m.child_sequence(&ctx, &scope(None, None));
    assert_eq!(seq, vec!["f2".to_string()]);
}

// Branch: the seen-set dedups a sync id appearing in two tabs.
#[test]
fn branch_child_sequence_dedup() {
    let m = model();
    let mut ctx = empty_ctx();
    let mut t1 = tab("t1");
    t1.zen_workspace = Some("w1".to_string());
    let mut t2 = tab("t1");
    t2.zen_workspace = Some("w1".to_string());
    ctx.all_tabs.push(t1);
    ctx.all_tabs.push(t2);
    ctx.syncable_tab_ids.insert("t1".to_string());
    let seq = m.child_sequence(&ctx, &scope(Some("w1"), None));
    assert_eq!(seq, vec!["t1".to_string()]);
}

// ---- project_tabs (:726) ----

// Branch: identity None (no usable url) -> skipped.
#[test]
fn branch_project_tabs_identity_none_skipped() {
    let m = model();
    let mut ctx = empty_ctx();
    let mut t = tab("t1");
    t.entries.push(Entry {
        url: String::new(),
        title: String::new(),
    });
    ctx.tabs.push(t);
    let mut map = HashMap::new();
    m.project_tabs(&mut map, &ctx);
    assert!(map.is_empty());
}

// Branch: normal tab -> inserted with essential false, pinned as-is,
// workspaceUuid kept, folderId None.
#[test]
fn branch_project_tabs_basic() {
    let m = model();
    let mut ctx = empty_ctx();
    let mut t = tab("t1");
    t.entries.push(Entry {
        url: "https://example.com".to_string(),
        title: "Ex".to_string(),
    });
    t.zen_workspace = Some("w1".to_string());
    ctx.tabs.push(t);
    let mut map = HashMap::new();
    m.project_tabs(&mut map, &ctx);
    let rec = map.get("t1").expect("tab record");
    assert_eq!(rec.kind, RecordKind::Tab);
    assert_eq!(rec.data["essential"], json!(false));
    assert_eq!(rec.data["pinned"], json!(false));
    assert_eq!(rec.data["workspaceUuid"], json!("w1"));
    assert_eq!(rec.data["folderId"], json!(null));
}

// Branch: essential tab -> pinned forced true and workspaceUuid nulled.
#[test]
fn branch_project_tabs_essential() {
    let m = model();
    let mut ctx = empty_ctx();
    let mut t = tab("t1");
    t.entries.push(Entry {
        url: "https://example.com".to_string(),
        title: String::new(),
    });
    t.zen_essential = true;
    t.zen_workspace = Some("w1".to_string());
    ctx.tabs.push(t);
    let mut map = HashMap::new();
    m.project_tabs(&mut map, &ctx);
    let rec = map.get("t1").expect("tab record");
    assert_eq!(rec.data["essential"], json!(true));
    assert_eq!(rec.data["pinned"], json!(true));
    assert_eq!(rec.data["workspaceUuid"], json!(null));
}

// Branch: pinned tab -> pinned true in the record.
#[test]
fn branch_project_tabs_pinned() {
    let m = model();
    let mut ctx = empty_ctx();
    let mut t = tab("t1");
    t.entries.push(Entry {
        url: "https://example.com".to_string(),
        title: String::new(),
    });
    t.pinned = true;
    ctx.tabs.push(t);
    let mut map = HashMap::new();
    m.project_tabs(&mut map, &ctx);
    assert_eq!(map.get("t1").unwrap().data["pinned"], json!(true));
}

// Branch: group_id resolves to a split parent -> folderId = that parent.
#[test]
fn branch_project_tabs_folder_of_split() {
    let m = model();
    let mut ctx = empty_ctx();
    let mut t = tab("t1");
    t.entries.push(Entry {
        url: "https://example.com".to_string(),
        title: String::new(),
    });
    t.group_id = Some("g1".to_string());
    ctx.tabs.push(t);
    ctx.split_ids.insert("g1".to_string());
    ctx.split_parents
        .insert("g1".to_string(), Some("f1".to_string()));
    let mut map = HashMap::new();
    m.project_tabs(&mut map, &ctx);
    assert_eq!(map.get("t1").unwrap().data["folderId"], json!("f1"));
}

// Branch: group_id is a plain folder -> folderId = the group id itself.
#[test]
fn branch_project_tabs_folder_of_folder() {
    let m = model();
    let mut ctx = empty_ctx();
    let mut t = tab("t1");
    t.entries.push(Entry {
        url: "https://example.com".to_string(),
        title: String::new(),
    });
    t.group_id = Some("f1".to_string());
    ctx.tabs.push(t);
    ctx.folder_ids.insert("f1".to_string());
    let mut map = HashMap::new();
    m.project_tabs(&mut map, &ctx);
    assert_eq!(map.get("t1").unwrap().data["folderId"], json!("f1"));
}

// ---- project_containers (:618) ----

// Branch: identity with an empty name -> skipped.
#[test]
fn branch_project_containers_empty_name() {
    let m = model();
    m.contextual_identity_service
        .identities
        .lock()
        .unwrap()
        .push(identity(1, "", "fingerprint", "blue"));
    let mut map = HashMap::new();
    m.project_containers(&mut map);
    assert!(map.is_empty());
}

// Branch: user_context_id 0 -> guid_for_context_id returns None -> skipped.
#[test]
fn branch_project_containers_zero_context_skipped() {
    let m = model();
    m.contextual_identity_service
        .identities
        .lock()
        .unwrap()
        .push(identity(0, "Zero", "", ""));
    let mut map = HashMap::new();
    m.project_containers(&mut map);
    assert!(map.is_empty());
}

// Branch: builtin context id -> guid `builtin-<id>` with icon and color.
#[test]
fn branch_project_containers_builtin_inserted() {
    let m = model();
    m.contextual_identity_service
        .identities
        .lock()
        .unwrap()
        .push(identity(1, "Work", "fingerprint", "blue"));
    let mut map = HashMap::new();
    m.project_containers(&mut map);
    let rec = map.get("builtin-1").expect("container record");
    assert_eq!(rec.kind, RecordKind::Container);
    assert_eq!(rec.data["name"], json!("Work"));
    assert_eq!(rec.data["icon"], json!("fingerprint"));
    assert_eq!(rec.data["color"], json!("blue"));
}

// Branch: empty icon/color stay empty strings in the record.
#[test]
fn branch_project_containers_empty_icon_color() {
    let m = model();
    m.contextual_identity_service
        .identities
        .lock()
        .unwrap()
        .push(identity(2, "Shop", "", ""));
    let mut map = HashMap::new();
    m.project_containers(&mut map);
    let rec = map.get("builtin-2").expect("container record");
    assert_eq!(rec.data["icon"], json!(""));
    assert_eq!(rec.data["color"], json!(""));
}

// Branch: synthesized container with the SAME name -> skipped (already ok).
#[test]
fn branch_project_containers_synthesized_same_name() {
    let m = model();
    m.data
        .lock()
        .unwrap()
        .synthesized_containers
        .insert("builtin-2".to_string(), "Shop".to_string());
    m.contextual_identity_service
        .identities
        .lock()
        .unwrap()
        .push(identity(2, "Shop", "", ""));
    let mut map = HashMap::new();
    m.project_containers(&mut map);
    assert!(map.is_empty());
}

// Branch: synthesized container with a DIFFERENT name -> re-inserted.
#[test]
fn branch_project_containers_synthesized_diff_name() {
    let m = model();
    m.data
        .lock()
        .unwrap()
        .synthesized_containers
        .insert("builtin-3".to_string(), "Old".to_string());
    m.contextual_identity_service
        .identities
        .lock()
        .unwrap()
        .push(identity(3, "New", "", ""));
    let mut map = HashMap::new();
    m.project_containers(&mut map);
    assert_eq!(map.get("builtin-3").unwrap().data["name"], json!("New"));
}

// ---- project_spaces (:648) ----

// Branch: empty uuid -> skipped.
#[test]
fn branch_project_spaces_empty_uuid() {
    let m = model();
    let ctx = empty_ctx();
    let spaces = vec![SpaceData {
        uuid: String::new(),
        name: "NoUuid".to_string(),
        ..Default::default()
    }];
    let mut map = HashMap::new();
    m.project_spaces(&mut map, &ctx, &spaces);
    assert!(map.is_empty());
}

// Branch: basic space -> containerGuid builtin-<id>, children empty.
#[test]
fn branch_project_spaces_basic() {
    let m = model();
    let ctx = empty_ctx();
    let spaces = vec![SpaceData {
        uuid: "u1".to_string(),
        name: "Work".to_string(),
        container_tab_id: 2,
        ..Default::default()
    }];
    let mut map = HashMap::new();
    m.project_spaces(&mut map, &ctx, &spaces);
    let rec = map.get("u1").expect("space record");
    assert_eq!(rec.kind, RecordKind::Space);
    assert_eq!(rec.data["containerGuid"], json!("builtin-2"));
    assert_eq!(rec.data["children"], json!([]));
}

// Branch: containerTabId 0 -> containerGuid null.
#[test]
fn branch_project_spaces_zero_container_null() {
    let m = model();
    let ctx = empty_ctx();
    let spaces = vec![SpaceData {
        uuid: "u1".to_string(),
        container_tab_id: 0,
        ..Default::default()
    }];
    let mut map = HashMap::new();
    m.project_spaces(&mut map, &ctx, &spaces);
    assert_eq!(map.get("u1").unwrap().data["containerGuid"], json!(null));
}

// Branch: children computed through the space scope (workspace match).
#[test]
fn branch_project_spaces_children_from_scope() {
    let m = model();
    let mut ctx = empty_ctx();
    let mut t = tab("t1");
    t.zen_workspace = Some("u1".to_string());
    ctx.all_tabs.push(t);
    ctx.syncable_tab_ids.insert("t1".to_string());
    let spaces = vec![SpaceData {
        uuid: "u1".to_string(),
        ..Default::default()
    }];
    let mut map = HashMap::new();
    m.project_spaces(&mut map, &ctx, &spaces);
    assert_eq!(map.get("u1").unwrap().data["children"], json!(["t1"]));
}

// ---- project_folders (:684) ----

// Branch: live folder -> mock live data missing -> fid held in pending,
// nothing inserted.
#[test]
fn branch_project_folders_live_skipped_pending() {
    let m = model();
    let mut ctx = empty_ctx();
    let f = FolderData {
        id: "lf1".to_string(),
        is_live_folder: true,
        ..Default::default()
    };
    ctx.folders.push(f);
    let mut map = HashMap::new();
    let mut pending = HashSet::new();
    m.project_folders(&mut map, &ctx, &mut pending);
    assert!(map.is_empty());
    assert!(pending.contains("lf1"));
}

// Branch: regular folder -> inserted with live null and folder-scope
// children.
#[test]
fn branch_project_folders_regular_inserted() {
    let m = model();
    let mut ctx = empty_ctx();
    let f = FolderData {
        id: "f1".to_string(),
        name: "Docs".to_string(),
        ..Default::default()
    };
    ctx.folders.push(f);
    let mut t = tab("t1");
    t.group_id = Some("f1".to_string());
    ctx.all_tabs.push(t);
    ctx.syncable_tab_ids.insert("t1".to_string());
    let mut map = HashMap::new();
    let mut pending = HashSet::new();
    m.project_folders(&mut map, &ctx, &mut pending);
    let rec = map.get("f1").expect("folder record");
    assert_eq!(rec.kind, RecordKind::Folder);
    assert_eq!(rec.data["name"], json!("Docs"));
    assert_eq!(rec.data["live"], json!(null));
    assert_eq!(rec.data["children"], json!(["t1"]));
    assert!(pending.is_empty());
}

// ---- project_layout (:781) ----

// Branch: no spaces -> early return, no layout key at all.
#[test]
fn branch_project_layout_no_spaces() {
    let m = model();
    let ctx = empty_ctx();
    let mut map = HashMap::new();
    m.project_layout(&mut map, &ctx, &[]);
    assert!(map.is_empty());
}

// Branch: essentials grouped by container guid; non-essential tabs skipped.
#[test]
fn branch_project_layout_essentials_grouped() {
    let m = model();
    let mut ctx = empty_ctx();
    let mut e1 = tab("t1");
    e1.zen_essential = true;
    e1.user_context_id = 1;
    let mut e2 = tab("t2");
    e2.zen_essential = true;
    e2.user_context_id = 2;
    let normal = tab("t3");
    ctx.tabs.push(e1);
    ctx.tabs.push(e2);
    ctx.tabs.push(normal);
    let spaces = vec![SpaceData {
        uuid: "u1".to_string(),
        ..Default::default()
    }];
    let mut map = HashMap::new();
    m.project_layout(&mut map, &ctx, &spaces);
    let rec = map.get("layout").expect("layout record");
    assert_eq!(rec.kind, RecordKind::Layout);
    assert_eq!(rec.data["essentials"]["builtin-1"], json!(["t1"]));
    assert_eq!(rec.data["essentials"]["builtin-2"], json!(["t2"]));
    assert!(rec.data["essentials"].get("t3").is_none());
}

// Branch: essential tab without a resolvable guid -> "default" key.
#[test]
fn branch_project_layout_essentials_default_key() {
    let m = model();
    let mut ctx = empty_ctx();
    let mut e = tab("t1");
    e.zen_essential = true;
    e.user_context_id = 0;
    ctx.tabs.push(e);
    let spaces = vec![SpaceData {
        uuid: "u1".to_string(),
        ..Default::default()
    }];
    let mut map = HashMap::new();
    m.project_layout(&mut map, &ctx, &spaces);
    let rec = map.get("layout").expect("layout record");
    assert_eq!(rec.data["essentials"]["default"], json!(["t1"]));
}

// Branch: empty uuids filtered from the layout spaces list.
#[test]
fn branch_project_layout_spaces_filter_empty() {
    let m = model();
    let ctx = empty_ctx();
    let spaces = vec![
        SpaceData {
            uuid: String::new(),
            ..Default::default()
        },
        SpaceData {
            uuid: "u1".to_string(),
            ..Default::default()
        },
    ];
    let mut map = HashMap::new();
    m.project_layout(&mut map, &ctx, &spaces);
    let rec = map.get("layout").expect("layout record");
    assert_eq!(rec.data["spaces"], json!(["u1"]));
}

// ---- collect_held_ids (:571) ----

// Branch: sync_normal_tabs on -> immediate return, nothing held.
#[test]
fn branch_collect_held_normal_tabs_on() {
    let mut m = model();
    m.sync_normal_tabs = true;
    let mut ctx = empty_ctx();
    ctx.all_tabs.push(tab("t1"));
    let sidebar = SidebarData::default();
    let mut pending = HashSet::new();
    m.collect_held_ids(&ctx, &sidebar, &mut pending);
    assert!(pending.is_empty());
}

// Branch: material but not syncable (sync off, not pinned/essential) -> held.
#[test]
fn branch_collect_held_material_not_syncable() {
    let m = model();
    let mut ctx = empty_ctx();
    ctx.all_tabs.push(tab("t1"));
    let sidebar = SidebarData::default();
    let mut pending = HashSet::new();
    m.collect_held_ids(&ctx, &sidebar, &mut pending);
    assert!(pending.contains("t1"));
}

// Branch: pinned tab is syncable -> not held.
#[test]
fn branch_collect_held_pinned_not_held() {
    let m = model();
    let mut ctx = empty_ctx();
    let mut t = tab("t1");
    t.pinned = true;
    ctx.all_tabs.push(t);
    let sidebar = SidebarData::default();
    let mut pending = HashSet::new();
    m.collect_held_ids(&ctx, &sidebar, &mut pending);
    assert!(pending.is_empty());
}

// Branch: essential tab is syncable -> not held.
#[test]
fn branch_collect_held_essential_not_held() {
    let m = model();
    let mut ctx = empty_ctx();
    let mut t = tab("t1");
    t.zen_essential = true;
    ctx.all_tabs.push(t);
    let sidebar = SidebarData::default();
    let mut pending = HashSet::new();
    m.collect_held_ids(&ctx, &sidebar, &mut pending);
    assert!(pending.is_empty());
}

// Branch: non-material tab (no sync id) -> never held.
#[test]
fn branch_collect_held_non_material_skipped() {
    let m = model();
    let mut ctx = empty_ctx();
    ctx.all_tabs.push(TabData::default());
    let sidebar = SidebarData::default();
    let mut pending = HashSet::new();
    m.collect_held_ids(&ctx, &sidebar, &mut pending);
    assert!(pending.is_empty());
}

// Branch: split group referencing a held tab -> the group id becomes pending.
#[test]
fn branch_collect_held_split_held_member() {
    let m = model();
    let mut ctx = empty_ctx();
    ctx.all_tabs.push(tab("t1"));
    let sidebar = SidebarData {
        split_view_data: vec![SplitData {
            group_id: "g1".to_string(),
            tabs: vec!["t1".to_string()],
            ..Default::default()
        }],
        ..Default::default()
    };
    let mut pending = HashSet::new();
    m.collect_held_ids(&ctx, &sidebar, &mut pending);
    assert!(pending.contains("g1"));
    assert!(pending.contains("t1"));
}

// Branch: split group already in split_ids -> skipped.
#[test]
fn branch_collect_held_split_in_split_ids() {
    let m = model();
    let mut ctx = empty_ctx();
    ctx.all_tabs.push(tab("t1"));
    ctx.split_ids.insert("g1".to_string());
    let sidebar = SidebarData {
        split_view_data: vec![SplitData {
            group_id: "g1".to_string(),
            tabs: vec!["t1".to_string()],
            ..Default::default()
        }],
        ..Default::default()
    };
    let mut pending = HashSet::new();
    m.collect_held_ids(&ctx, &sidebar, &mut pending);
    assert!(!pending.contains("g1"));
}

// Branch: split with no held member -> group not pending.
#[test]
fn branch_collect_held_split_no_held_member() {
    let m = model();
    let mut ctx = empty_ctx();
    ctx.all_tabs.push(tab("t1"));
    let sidebar = SidebarData {
        split_view_data: vec![SplitData {
            group_id: "g9".to_string(),
            tabs: vec!["t9".to_string()],
            ..Default::default()
        }],
        ..Default::default()
    };
    let mut pending = HashSet::new();
    m.collect_held_ids(&ctx, &sidebar, &mut pending);
    assert!(!pending.contains("g9"));
}

// Branch: split with an empty group id -> skipped.
#[test]
fn branch_collect_held_split_empty_group() {
    let m = model();
    let mut ctx = empty_ctx();
    ctx.all_tabs.push(tab("t1"));
    let sidebar = SidebarData {
        split_view_data: vec![SplitData {
            group_id: String::new(),
            tabs: vec!["t1".to_string()],
            ..Default::default()
        }],
        ..Default::default()
    };
    let mut pending = HashSet::new();
    m.collect_held_ids(&ctx, &sidebar, &mut pending);
    assert!(!pending.contains(""));
}
