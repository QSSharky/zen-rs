// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `workspaceElement(workspaceId)` —
// `src/zen/spaces/ZenSpaceManager.mjs:338` (Q2647): the element
// lookup with the typeof guard. Pins from probe b123_probe.js P2
// (Node v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::{workspace_element, WorkspaceIdInput};

#[test]
fn unit_string_passthrough() {
    // P2a: a string id passes through to the DOM read untouched.
    let mut received = String::new();
    let got = workspace_element(WorkspaceIdInput::Id("ws-1".into()), |id| {
        received = id.clone().unwrap_or_default();
        Some(1)
    });
    assert_eq!(got, Some(1));
    assert_eq!(received, "ws-1");
}

#[test]
fn unit_object_uuid_read() {
    // P2b: a non-string object — its .uuid feeds the read.
    let mut received = String::new();
    let got = workspace_element(WorkspaceIdInput::ObjectUuid(Some("ws-2".into())), |id| {
        received = id.clone().unwrap_or_default();
        Some(2)
    });
    assert_eq!(got, Some(2));
    assert_eq!(received, "ws-2");
}

#[test]
fn unit_object_no_uuid_undefined_arg() {
    // P2c: `workspaceId?.uuid` on a uuid-less object — undefined;
    // the seam receives None (the host maps it to null).
    let mut received = Option::<String>::None;
    let got = workspace_element(WorkspaceIdInput::ObjectUuid(None), |id| {
        received = id.clone();
        None
    });
    assert_eq!(got, None);
    assert!(received.is_none());
}

#[test]
fn unit_null_object() {
    // P2d: `?.` on null — undefined, same as P2c.
    let got = workspace_element(WorkspaceIdInput::ObjectUuid(None), |_| None);
    assert_eq!(got, None);
}

#[test]
fn unit_empty_string_id() {
    // The string leg accepts the EMPTY string too (typeof
    // "string" — no falsy guard here, unlike Q2680): the seam
    // receives Some("").
    let mut received = Option::<String>::None;
    workspace_element(WorkspaceIdInput::Id(String::new()), |id| {
        received = id.clone();
        Some(3)
    });
    assert_eq!(received, Some(String::new()));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference (ZenSpaceManager.mjs:339-342): explicit
    // branch on the input kind.
    let reference = |input: &WorkspaceIdInput| -> Option<String> {
        match input {
            WorkspaceIdInput::Id(id) => {
                if id.is_empty() {
                    Some(String::new())
                } else {
                    Some(id.clone())
                }
            }
            WorkspaceIdInput::ObjectUuid(uuid) => uuid.clone(),
        }
    };
    for input in [
        WorkspaceIdInput::Id("ws-1".into()),
        WorkspaceIdInput::Id(String::new()),
        WorkspaceIdInput::ObjectUuid(Some("ws-2".into())),
        WorkspaceIdInput::ObjectUuid(None),
    ] {
        let mut port_seen = Option::<String>::None;
        workspace_element(input.clone(), |id| {
            port_seen = id.clone();
            None
        });
        assert_eq!(port_seen, reference(&input), "input={input:?}");
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — the identical resolved argument.
    for i in 0..1000 {
        let mut seen = String::new();
        workspace_element(WorkspaceIdInput::Id(format!("ws-{i}")), |id| {
            seen = id.unwrap_or_default();
            None
        });
        assert_eq!(seen, format!("ws-{i}"));
    }
}

#[test]
fn security_no_surface() {
    // The domain is the enum + seam: hostile ids are inert data
    // (passed to the seam, never interpreted); the input kind
    // discriminator is exhaustive (every variant has a path).
    for input in [
        WorkspaceIdInput::Id("<script>alert(1)</script>".into()),
        WorkspaceIdInput::ObjectUuid(Some("'; rm -rf /".into())),
        WorkspaceIdInput::ObjectUuid(None),
    ] {
        let _ = workspace_element(input, |_| None);
    }
}
