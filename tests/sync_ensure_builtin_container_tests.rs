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

// ---- P4 RETRO zen/sync: per-branch tests for ensure_builtin_container ----
// Host: model.rs :1272. Branches: existing-context early return, the
// create path (identity + register + synthesized record), non-builtin guid
// (`builtin_id_for_guid` None -> `?`), and idempotency of the create path.
// The `builtin_container_preset` None arm is unreachable: builtin ids are
// restricted to 1..=4, which all have presets.

// Branch: guid already resolves -> early return, no identity created.
#[test]
fn branch_ensure_existing_context() {
    let m = ZenSpacesSyncModel::new("");
    assert_eq!(m.ensure_builtin_container("builtin-1"), Some(1));
    assert!(m
        .contextual_identity_service
        .identities
        .lock()
        .unwrap()
        .is_empty());
}

// Branch: create path reached by shadowing the builtin id in `containers`;
// the new identity gets the next mock id (100) and is registered.
#[test]
fn branch_ensure_create_synthesizes() {
    let m = ZenSpacesSyncModel::new("");
    m.register_container_guid("custom", 1);
    let new_id = m.ensure_builtin_container("builtin-1").expect("created");
    assert_eq!(new_id, 100);
    let identities = m.contextual_identity_service.identities.lock().unwrap();
    assert_eq!(identities.len(), 1);
    assert_eq!(identities[0].name, "user-context-personal2");
    assert_eq!(identities[0].icon, "fingerprint");
    assert_eq!(identities[0].color, "blue");
}

// Branch: after creation the guid resolves via the new mapping (idempotent).
#[test]
fn branch_ensure_create_idempotent() {
    let m = ZenSpacesSyncModel::new("");
    m.register_container_guid("custom", 1);
    let first = m.ensure_builtin_container("builtin-1").expect("created");
    let second = m.ensure_builtin_container("builtin-1").expect("stable");
    assert_eq!(first, second);
    assert_eq!(
        m.contextual_identity_service
            .identities
            .lock()
            .unwrap()
            .len(),
        1
    );
}

// Branch: non-builtin guid -> builtin_id_for_guid None -> early None.
#[test]
fn branch_ensure_non_builtin_none() {
    let m = ZenSpacesSyncModel::new("");
    assert_eq!(m.ensure_builtin_container("nope"), None);
    assert!(m
        .contextual_identity_service
        .identities
        .lock()
        .unwrap()
        .is_empty());
}
