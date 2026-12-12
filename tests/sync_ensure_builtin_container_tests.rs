/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

use rewritten_rust::zen::sync::model::{
    builtin_container_preset, builtin_id_for_guid, ZenSpacesSyncModel,
};

#[test]
fn test_builtin_presets() {
    assert_eq!(
        builtin_container_preset(1),
        Some(("user-context-personal2", "fingerprint", "blue"))
    );
    assert_eq!(
        builtin_container_preset(4),
        Some(("user-context-shopping2", "cart", "pink"))
    );
    assert_eq!(builtin_container_preset(5), None);
}

#[test]
fn test_ensure_builtin_container() {
    let m = ZenSpacesSyncModel::new("");
    // `builtin-1` -> `contextIdForGuid` returns 1 if no mapping + public identity (mock)
    assert!(m.ensure_builtin_container("builtin-1").is_some());
    assert!(m.ensure_builtin_container("unknown").is_none());
    assert!(builtin_id_for_guid("builtin-1").is_some());
}

#[test]
fn test_register_forget() {
    let m = ZenSpacesSyncModel::new("");
    m.register_container_guid("g", 10);
    assert_eq!(m.context_id_for_guid("g"), Some(10));
    m.forget_container_guid("g");
    assert_eq!(m.context_id_for_guid("g"), None);
}

#[test]
fn test_security_inert() {
    let m = ZenSpacesSyncModel::new("");
    let _ = m.ensure_builtin_container("<script>alert(1)</script>");
    let _ = m.register_container_guid("; rm -rf /", u64::MAX);
}
