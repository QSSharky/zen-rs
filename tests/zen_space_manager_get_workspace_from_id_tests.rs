// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getWorkspaceFromId(id)` —
// `src/zen/spaces/ZenSpaceManager.mjs:798` (Q2679): the workspace
// lookup by uuid with the try/catch. Pins from probe b123_probe.js
// P3 (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::spaces::{get_workspace_from_id, Workspace};

fn workspaces() -> Vec<Workspace> {
    vec![
        Workspace {
            uuid: "ws-1".into(),
            container_tab_id: 1,
        },
        Workspace {
            uuid: "ws-2".into(),
            container_tab_id: 2,
        },
    ]
}

fn reference_find(id: &str, list: &[Workspace]) -> Option<Workspace> {
    // Independent test reference (ZenSpaceManager.mjs:800): an
    // index loop instead of the iterator find.
    for (index, workspace) in list.iter().enumerate() {
        if workspace.uuid == id {
            // The FIRST match wins (find semantics).
            return Some(list[index].clone());
        }
    }
    None
}

#[test]
fn unit_found_strict() {
    // P3a: the uuid matches — the workspace returns.
    let got = get_workspace_from_id("ws-2", || Ok(workspaces()));
    assert_eq!(got.map(|w| w.uuid), Some("ws-2".into()));
}

#[test]
fn unit_case_strict() {
    // P3c: `===` is CASE-SENSITIVE — "WS-1" matches nothing.
    let got = get_workspace_from_id("WS-1", || Ok(workspaces()));
    assert_eq!(got, None);
}

#[test]
fn unit_not_found_none() {
    // P3b: no match — Array.find yields undefined (folded None).
    let got = get_workspace_from_id("ws-3", || Ok(workspaces()));
    assert_eq!(got, None);
}

#[test]
fn unit_throw_none() {
    // P3d: the loader throws — the catch leg yields null (folded
    // None). QUIRK (P3e): the no-match leg is undefined, the catch
    // leg is null — both falsy, both None in the port.
    let got = get_workspace_from_id("ws-1", || Err(()));
    assert_eq!(got, None);
}

#[test]
fn unit_first_match_wins() {
    // The find semantics: duplicate uuids — the FIRST match wins.
    let dup = vec![
        Workspace {
            uuid: "dup".into(),
            container_tab_id: 11,
        },
        Workspace {
            uuid: "dup".into(),
            container_tab_id: 22,
        },
    ];
    let got = get_workspace_from_id("dup", || Ok(dup));
    assert_eq!(got.map(|w| w.container_tab_id), Some(11));
}

#[test]
fn unit_empty_id_matches_empty_uuid() {
    // The strict equality on the EMPTY string — a workspace with
    // an empty uuid matches (no falsy guard in this port).
    let with_empty = vec![Workspace {
        uuid: String::new(),
        container_tab_id: 7,
    }];
    let got = get_workspace_from_id("", || Ok(with_empty));
    assert_eq!(got.map(|w| w.container_tab_id), Some(7));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The port and the index-loop reference agree across the
    // domain (ids × lists).
    let list = workspaces();
    for id in ["ws-1", "ws-2", "ws-3", "", "WS-1"] {
        assert_eq!(
            get_workspace_from_id(id, || Ok(list.clone())),
            reference_find(id, &list),
            "id={id}"
        );
    }
}

#[test]
fn family_livetome_absent() {
    // Unlike Q2680 (resolveWorkspaceFromCLIString), this lookup has
    // NO lieToMe parameter — the plain getWorkspaces() feed (the
    // loader-seam signature witness).
    let got = get_workspace_from_id("ws-1", || Ok(workspaces()));
    assert_eq!(got.map(|w| w.uuid), Some("ws-1".into()));
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical results.
    for i in 0..1000 {
        let id = if i % 2 == 0 { "ws-1" } else { "nope" };
        assert_eq!(
            get_workspace_from_id(id, || Ok(workspaces()))
                .map(|w| w.uuid)
                .unwrap_or_default(),
            if i % 2 == 0 { "ws-1" } else { "" },
            "i={i}"
        );
    }
}

#[test]
fn security_no_surface() {
    // The domain is &str + list: hostile ids are inert data
    // (compared, never interpreted); the lookup is total (every id
    // has a defined result).
    for id in [
        "<script>alert(1)</script>",
        "'; rm -rf /",
        "",
        "ws-1",
        "a".repeat(10_000).as_str(),
    ] {
        let _ = get_workspace_from_id(id, || Ok(workspaces()));
    }
}
