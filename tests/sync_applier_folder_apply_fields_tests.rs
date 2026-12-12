/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::folder_apply_fields;
use serde_json::json;

#[test]
fn test_defaults() {
    let f = folder_apply_fields("f", &json!({}), Some("active"));
    assert_eq!(f.name, "Folder");
    assert_eq!(f.workspace_uuid, Some("active".into()));
    assert!(f.collapsed);
    assert!(!f.is_live_folder);
}

#[test]
fn test_name_workspace_icon_parent() {
    let f = folder_apply_fields(
        "f",
        &json!({"name":"N","workspaceUuid":"ws","icon":"i","parentFolderId":"p","live":{"x":1}}),
        Some("active"),
    );
    assert_eq!(f.name, "N");
    assert_eq!(f.workspace_uuid, Some("ws".into()));
    assert_eq!(f.icon, Some("i".into()));
    assert_eq!(f.parent_folder_id, Some("p".into()));
    assert!(f.is_live_folder);
}

#[test]
fn test_security_inert() {
    let _ = folder_apply_fields(
        "<script>alert(1)</script>",
        &json!({"name":"; rm -rf /"}),
        None,
    );
}
