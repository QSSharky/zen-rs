// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B382 (2026-12-20): backs queue Q2778 isBookmarkInAnotherWorkspace
// — original src/zen/spaces/ZenSpaceManager.mjs:3451-3474. Ground
// truth: probe b382_probe.js 12/12 (pins P1-P12). PURE — no seams;
// the cache entries are host-extracted (workspace uuid, guid list)
// pairs — the storage shape is a plain object
// {uuid: [guid strings]} (ZenSpaceBookmarksStorage.js:201-208).
#![forbid(unsafe_code)]

// Clean-room unit under test: `is_bookmark_in_another_workspace` —
// zen/spaces/manager_getters.rs. Порядок аргументов структурно
// повторяет сигнатуру порта (класс B270 закрыт).
use rewritten_rust::zen::spaces::is_bookmark_in_another_workspace;

/// Owned-shorthand helper: (uuid, [guids]) pairs.
fn entries(pairs: &[(&str, &[&str])]) -> Vec<(String, Vec<String>)> {
    pairs
        .iter()
        .map(|(uuid, guids)| {
            (
                (*uuid).to_string(),
                guids.iter().map(|g| g.to_string()).collect(),
            )
        })
        .collect()
}

// P1 — empty entries (no cache / the private-path []): false. The
// falsy-guard fast path and the empty-loop path agree.
#[test]
fn behavioral_empty_entries() {
    assert!(!is_bookmark_in_another_workspace(
        Some("g1"),
        Some("w1"),
        &[]
    ));
}

// P2 — guid ONLY in another workspace: true.
#[test]
fn behavioral_other_only() {
    let e = entries(&[("w1", &["g2"][..]), ("w2", &["g1"][..])]);
    assert!(is_bookmark_in_another_workspace(Some("g1"), Some("w1"), &e));
}

// P3 — guid ONLY in the active workspace: false.
#[test]
fn behavioral_active_only() {
    let e = entries(&[("w1", &["g1"][..]), ("w2", &["g2"][..])]);
    assert!(!is_bookmark_in_another_workspace(
        Some("g1"),
        Some("w1"),
        &e
    ));
}

// P4 — guid in BOTH active and another: false (isInOther &&
// !isInActive — the active presence VETOES).
#[test]
fn behavioral_both_active_and_other() {
    let e = entries(&[("w1", &["g1"][..]), ("w2", &["g1"][..])]);
    assert!(!is_bookmark_in_another_workspace(
        Some("g1"),
        Some("w1"),
        &e
    ));
}

// P5 — guid in TWO non-active workspaces: true (the flag, not a
// count — no early break needed for the result).
#[test]
fn behavioral_two_others() {
    let e = entries(&[("w2", &["g1"][..]), ("w3", &["g1"][..])]);
    assert!(is_bookmark_in_another_workspace(Some("g1"), Some("w1"), &e));
}

// P6 — guid not present anywhere: false.
#[test]
fn behavioral_absent() {
    let e = entries(&[("w1", &["g1"][..]), ("w2", &["g2"][..])]);
    assert!(!is_bookmark_in_another_workspace(
        Some("g9"),
        Some("w1"),
        &e
    ));
}

// P7 — bookmarkGuid undefined (None): includes(undefined) on a
// STRING guid list is FALSE -> false everywhere.
#[test]
fn behavioral_undefined_guid() {
    let e = entries(&[("w1", &["g1"][..]), ("w2", &["g2"][..])]);
    assert!(!is_bookmark_in_another_workspace(None, Some("w1"), &e));
}

// P8 — active workspace nullish (None): string key === nullish is
// FALSE -> EVERY match counts as "other" -> true when any matches.
#[test]
fn behavioral_nullish_active() {
    let e = entries(&[("w1", &["g1"][..])]);
    assert!(is_bookmark_in_another_workspace(Some("g1"), None, &e));
}

// P9 — the guid DUPLICATED inside one workspace list: includes is
// still true (one flag, not a count).
#[test]
fn behavioral_duplicate_in_list() {
    let e = entries(&[("w2", &["g1", "g1"][..])]);
    assert!(is_bookmark_in_another_workspace(Some("g1"), Some("w1"), &e));
}

// P10 — entry with an EMPTY guid list: no match.
#[test]
fn behavioral_empty_guid_list() {
    let e = entries(&[("w2", &[][..]), ("w3", &[][..])]);
    assert!(!is_bookmark_in_another_workspace(
        Some("g1"),
        Some("w1"),
        &e
    ));
}

// P11 — ORDER-INDEPENDENCE: the same data shuffled gives the same
// result (booleans only; no early break; the Object-entries order
// is not an observable for the RESULT).
#[test]
fn behavioral_order_independence() {
    let base = entries(&[
        ("w1", &["gX"][..]),
        ("w2", &["g1"][..]),
        ("w3", &["g1", "g2"][..]),
    ]);
    let mut shuffled = base.clone();
    shuffled = vec![
        shuffled[2].clone(),
        shuffled[0].clone(),
        shuffled[1].clone(),
    ];
    assert_eq!(
        is_bookmark_in_another_workspace(Some("g1"), Some("w1"), &shuffled),
        is_bookmark_in_another_workspace(Some("g1"), Some("w1"), &base)
    );
}

// P12 — multi-guid lists: only the TARGET guid matters (the others
// in the lists are irrelevant).
#[test]
fn behavioral_multi_guid_lists() {
    let e = entries(&[("w1", &["g1", "g3"][..]), ("w2", &["g2", "g4"][..])]);
    assert!(is_bookmark_in_another_workspace(Some("g2"), Some("w1"), &e));
}
