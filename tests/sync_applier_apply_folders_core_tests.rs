/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::applier::apply_folders_core;
use serde_json::json;

#[test]
fn test_parents_before_children() {
    let folders = vec![
        (
            "child".to_string(),
            json!({"name":"C","parentFolderId":"parent"}),
        ),
        ("parent".to_string(), json!({"name":"P"})),
    ];
    let out = apply_folders_core(&folders, None);
    assert_eq!(out[0].key, "parent");
    assert_eq!(out[1].key, "child");
}

#[test]
fn test_defaults() {
    let out = apply_folders_core(&[("f".to_string(), json!({}))], Some("active"));
    assert_eq!(out[0].name, "Folder");
    assert_eq!(out[0].workspace_uuid, Some("active".into()));
}

#[test]
fn test_security_inert() {
    let _ = apply_folders_core(
        &[(
            "<script>alert(1)</script>".to_string(),
            json!({"name":"; rm -rf /"}),
        )],
        None,
    );
}
