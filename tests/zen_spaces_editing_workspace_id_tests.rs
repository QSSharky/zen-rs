// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `editingWorkspaceId` getter —
// `src/zen/spaces/ZenGradientGenerator.mjs:2404` (Q2504): the pure
// projection of the caller-owned editing-workspace state (field :2402
// `= null`, JS null ≡ Rust None). Probe pins (/tmp/opencode/b092_probe.js
// E1/E2): null → None; "uuid-1" → Some("uuid-1"); the projection does
// NOT filter falsy values. NOT original-code runs.
use rewritten_rust::zen::spaces::editing_workspace_id;
use std::cell::RefCell;

#[test]
fn unit_null_state() {
    // Probe E1: the initial null state projects to None.
    assert_eq!(editing_workspace_id(&None), None);
}

#[test]
fn unit_some_state() {
    // Probe E2: the uuid string projects verbatim.
    let state = Some("uuid-1".to_string());
    assert_eq!(editing_workspace_id(&state), Some(&"uuid-1".to_string()));
}

#[test]
fn branch_empty_string_not_filtered() {
    // JS falsiness lives at the CONSUMERS — the getter projects "" as-is.
    let state = Some(String::new());
    assert_eq!(editing_workspace_id(&state), Some(&String::new()));
}

#[test]
fn branch_mutation_reflects() {
    // The state is caller-owned (B089 slice precedent): mutations are
    // visible through the getter (set → clear → set).
    let state = RefCell::new(None::<String>);
    assert_eq!(editing_workspace_id(&state.borrow()), None);
    *state.borrow_mut() = Some("w-1".to_string());
    assert_eq!(
        editing_workspace_id(&state.borrow()),
        Some(&"w-1".to_string())
    );
    *state.borrow_mut() = None;
    assert_eq!(editing_workspace_id(&state.borrow()), None);
}

#[test]
fn domain_unicode_identity() {
    // Domain: arbitrary uuid-ish strings (unicode included) project
    // identity — no encoding quirk in the projection.
    let state = Some("юникод-42-🎨".to_string());
    assert_eq!(editing_workspace_id(&state), state.as_ref());
}

#[test]
fn family_no_side_effects() {
    // Family: the projection NEVER mutates the state (pre/post compare).
    let state = Some("uuid-9".to_string());
    let before = state.clone();
    let _ = editing_workspace_id(&state);
    assert_eq!(state, before);
}

#[test]
fn purity_determinism() {
    // Repeated calls → identical results.
    let state = Some("uuid-1".to_string());
    for _ in 0..3 {
        assert_eq!(editing_workspace_id(&state), Some(&"uuid-1".to_string()));
        assert_eq!(editing_workspace_id(&None), None);
    }
}
