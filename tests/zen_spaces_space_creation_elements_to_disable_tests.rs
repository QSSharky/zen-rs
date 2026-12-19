// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B362 (2026-12-19): backs queue Q2593 elementsToDisable —
// original src/zen/spaces/ZenSpaceCreation.mjs:27. Ground
// truth: probe b362_probe.js 18/18 (pins E1-E8). The css
// sibling (Q3042) is name-only (the B348 self-citation
// discipline). The six command IDs are PORT-OWNED identifiers
// (the B359 header-name precedent).
#![forbid(unsafe_code)]

use rewritten_rust::zen::spaces::space_creation::elements_to_disable;

const EXPECTED: [&str; 6] = [
    "cmd_zenOpenWorkspacePanel",
    "cmd_zenOpenWorkspaceCreation",
    "cmd_zenOpenFolderCreation",
    "cmd_zenToggleSidebar",
    "cmd_newNavigatorTab",
    "cmd_newNavigatorTabNoEvent",
];

#[test]
fn unit_length_six() {
    // E1 — the length: six entries (:29-34).
    assert_eq!(elements_to_disable().len(), 6);
}

#[test]
fn unit_order_verbatim() {
    // E2 — the ORDER is verbatim (every index pinned — the
    // list order is part of the contract).
    assert_eq!(elements_to_disable(), EXPECTED);
}

#[test]
fn behavioral_fresh_array() {
    // E3 — the fresh-array semantics: mutating one call's
    // result does NOT touch the next call (the JS `return
    // [...]` builds a new array every time — the port Vec is
    // caller-owned).
    let mut first = elements_to_disable();
    first.push("tampered");
    first[0] = "mutated";
    assert_eq!(elements_to_disable(), EXPECTED);
}

#[test]
fn behavioral_unique() {
    // E4 — uniqueness: all six IDs distinct.
    let ids = elements_to_disable();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    let pre_len = sorted.len();
    sorted.dedup();
    assert_eq!(sorted.len(), pre_len);
    assert_eq!(sorted.len(), 6);
}

#[test]
fn unit_prefix_composition() {
    // E5 — the prefix composition: four cmd_zen + two
    // cmd_newNavigator (the structural check).
    let ids = elements_to_disable();
    let zen = ids.iter().filter(|id| id.starts_with("cmd_zen")).count();
    let nav = ids
        .iter()
        .filter(|id| id.starts_with("cmd_newNavigator"))
        .count();
    assert_eq!(zen, 4);
    assert_eq!(nav, 2);
}

#[test]
fn edge_non_empty() {
    // E6 — no empty entries (every ID is a non-empty string).
    let ids = elements_to_disable();
    assert!(ids.iter().all(|id| !id.is_empty()));
}

#[test]
fn purity_deterministic() {
    // E7 — purity: identical calls, identical content (x2).
    let first = elements_to_disable();
    let second = elements_to_disable();
    assert_eq!(first, second);
    assert_eq!(first, EXPECTED);
}

#[test]
fn behavioral_sequence_stability() {
    // E8 — the sequence list -> list -> list stays stable
    // (the call does not mutate any shared state).
    let a = elements_to_disable();
    let b = elements_to_disable();
    let c = elements_to_disable();
    assert_eq!(a.len(), 6);
    assert_eq!(b.len(), 6);
    assert_eq!(c.len(), 6);
    assert_eq!(a, b);
    assert_eq!(b, c);
}

#[test]
fn behavioral_zen_ids_exact() {
    // E9 (contract-derived, stricter than the probe) — the
    // four cmd_zen IDs are EXACTLY the expected subset (the
    // prefix-count check alone could pass with wrong
    // suffixes): panel/creation/folder/sidebar in the
    // original order.
    let ids = elements_to_disable();
    let zen: Vec<&str> = ids
        .iter()
        .filter(|id| id.starts_with("cmd_zen"))
        .copied()
        .collect();
    assert_eq!(
        zen,
        vec![
            "cmd_zenOpenWorkspacePanel",
            "cmd_zenOpenWorkspaceCreation",
            "cmd_zenOpenFolderCreation",
            "cmd_zenToggleSidebar",
        ]
    );
}
