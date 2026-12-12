// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::spaces::{active_workspace, ZenSpaceManager};

fn reference_active_workspace(manager: &ZenSpaceManager) -> Option<&str> {
    // Independent test reference for `get activeWorkspace() { return this.#activeWorkspace; }`, no DOM.
    manager.active_workspace.as_deref()
}

#[test]
fn unit_none_when_unset() {
    let manager = ZenSpaceManager::new();
    assert_eq!(active_workspace(&manager), None);
}

#[test]
fn unit_returns_active_workspace_uuid() {
    let mut manager = ZenSpaceManager::new();
    manager.active_workspace = Some("workspace-1".into());
    assert_eq!(active_workspace(&manager), Some("workspace-1"));
}

#[test]
fn edge_empty_string_preserved_unknown_not_dropped() {
    let mut manager = ZenSpaceManager::new();
    manager.active_workspace = Some(String::new());
    assert_eq!(active_workspace(&manager), Some(""));
    manager.active_workspace = Some("unknown".into());
    assert_eq!(active_workspace(&manager), Some("unknown"));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    for value in [
        None,
        Some(String::new()),
        Some("workspace-1".into()),
        Some("unknown".into()),
    ] {
        let mut manager = ZenSpaceManager::new();
        manager.active_workspace = value;
        assert_eq!(
            active_workspace(&manager),
            reference_active_workspace(&manager)
        );
    }
}

#[test]
fn security_inert_payloads_no_unsafe_no_panic_no_unknown_kind() {
    // `<script>`, `javascript:`, command-like workspace ids are returned as data; no DOM/FFI/command execution.
    let mut manager = ZenSpaceManager::new();
    manager.active_workspace = Some("<script>alert(1)</script>; rm -rf /".into());
    assert_eq!(
        active_workspace(&manager),
        Some("<script>alert(1)</script>; rm -rf /")
    );
}
