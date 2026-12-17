// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `isWorkspaceActive(workspace)` —
// `src/zen/spaces/ZenSpaceManager.mjs:1523` (Q2701 — size 3):
// `workspace.uuid === this.activeWorkspace` — STRICT equality.
// Citation: ZenSpaceManager.mjs:1523 — the queue row Q2701 (own
// line, exact, no range). Consumer mirror: :486
// `this.activeWorkspace === workspace.uuid` (=== symmetric).
// Pins from probe b192_probe.js P1/AS (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::is_workspace_active;

/// The IN-TEST reference — an independent strict-equality model
/// (explicit match, not the port's `is_some_and` chain).
fn ref_active(workspace_uuid: Option<&str>, active_workspace: &str) -> bool {
    match workspace_uuid {
        Some(uuid) => uuid == active_workspace,
        None => false,
    }
}

#[test]
fn unit_exact_match() {
    // P1: the same uuid → true.
    assert!(is_workspace_active(Some("abc-uuid"), "abc-uuid"));
}

#[test]
fn unit_mismatch() {
    // P1: different uuids → false.
    assert!(!is_workspace_active(Some("abc-uuid"), "xyz-uuid"));
}

#[test]
fn unit_null_uuid_vs_empty_false() {
    // P1 THE key strict-equality pin: a null uuid vs the empty
    // active workspace → FALSE (`null === ""` is false in JS —
    // the fold-to-bool trap the Option<&str> model avoids).
    assert!(!is_workspace_active(None, ""));
}

#[test]
fn unit_null_uuid_vs_uuid_false() {
    // P1: a null uuid vs a real active workspace → false.
    assert!(!is_workspace_active(None, "abc-uuid"));
}

#[test]
fn unit_empty_vs_empty_true() {
    // P1: empty-vs-empty → TRUE (`"" === ""` — the initial-state
    // witness: :63 initialises #activeWorkspace to "").
    assert!(is_workspace_active(Some(""), ""));
}

#[test]
fn unit_uuid_vs_empty_false() {
    // P1: a real uuid vs the empty active workspace → false.
    assert!(!is_workspace_active(Some("abc-uuid"), ""));
    // ... and the mirrored operands.
    assert!(!is_workspace_active(Some(""), "abc-uuid"));
}

#[test]
fn unit_mirror_symmetry() {
    // AS (probe): the :486 consumer mirror `this.activeWorkspace
    // === workspace.uuid` — === is SYMMETRIC: the answer does not
    // depend on the operand ORDER. The port fixes the :1524
    // order; the mirror witness: for every combo the swapped
    // comparison answers identically.
    for uuid in [Some(""), Some("abc"), Some("xyz"), None] {
        for active in ["", "abc", "xyz"] {
            let forward = is_workspace_active(uuid, active);
            // The :486 mirror — operands swapped:
            // `active === workspace.uuid`.
            let mirrored = match uuid {
                Some(u) => active == u,
                None => false, // "abc" === null → false (strict)
            };
            assert_eq!(forward, mirrored);
        }
    }
}

#[test]
fn unit_reference_equivalence() {
    // The port's answer equals the IN-TEST reference for every
    // combo of the observed value domain.
    for uuid in [Some(""), Some("abc"), Some("xyz"), None] {
        for active in ["", "abc", "xyz"] {
            assert_eq!(is_workspace_active(uuid, active), ref_active(uuid, active));
        }
    }
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 rounds — the answer is exact every round (the
    // port holds no state).
    for i in 0..1000 {
        let uuid = if i % 3 == 0 { Some("u") } else { None };
        assert_eq!(is_workspace_active(uuid, "u"), i % 3 == 0);
        assert!(!is_workspace_active(None, ""));
    }
}

#[test]
fn security_no_data_surface() {
    // SECURITY: the port takes the two observed values ONLY — no
    // closure, no host state, no FFI. No DOM, no panic; the
    // comparison is pure string equality.
    assert!(is_workspace_active(Some("safe"), "safe"));
    assert!(!is_workspace_active(Some("safe"), "Safe")); // case-strict
}
