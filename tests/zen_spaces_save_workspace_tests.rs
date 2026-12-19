// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B383 (2026-12-20): backs queue Q2699 saveWorkspace — original
// src/zen/spaces/ZenSpaceManager.mjs:1472-1500. Ground truth: probe
// b383_probe.js 12/12 (pins P1-P12). CARRIER: (uuid, entry) GENERIC
// pairs — the entry is OPAQUE (test T = String); the falsy gate on
// the insert ids mirrors JS ("" -> absent). PURE-mutation — the ONE
// seam (propagate) is recorded by a counter.
#![forbid(unsafe_code)]

// Clean-room unit under test: `save_workspace` — zen/spaces/
// manager_getters.rs. Порядок аргументов структурно повторяет
// сигнатуру порта (класс B270 закрыт).
use rewritten_rust::zen::spaces::save_workspace;
use std::cell::Cell;

/// Owned-shorthand helper: (uuid, entry) pairs.
fn pairs(items: &[(&str, &str)]) -> Vec<(String, String)> {
    items
        .iter()
        .map(|(uuid, entry)| ((*uuid).to_string(), (*entry).to_string()))
        .collect()
}

// P1 — guard TRUE: early return; NO mutation, NO propagate call.
#[test]
fn behavioral_guard() {
    let mut workspaces = pairs(&[("w0", "E0")]);
    let calls = Cell::new(0u32);
    save_workspace(
        ("w1".to_string(), "E1".to_string()),
        None,
        None,
        true,
        &mut workspaces,
        || calls.set(calls.get() + 1),
    );
    assert_eq!(workspaces, pairs(&[("w0", "E0")]));
    assert_eq!(calls.get(), 0);
}

// P2 — EXISTING uuid: replace IN PLACE (the index leg; order kept).
#[test]
fn behavioral_replace_in_place() {
    let mut workspaces = pairs(&[("w1", "E1"), ("w2", "E2"), ("w3", "E3")]);
    let calls = Cell::new(0u32);
    save_workspace(
        ("w2".to_string(), "E2x".to_string()),
        None,
        None,
        false,
        &mut workspaces,
        || calls.set(calls.get() + 1),
    );
    assert_eq!(
        workspaces,
        pairs(&[("w1", "E1"), ("w2", "E2x"), ("w3", "E3")])
    );
    assert_eq!(calls.get(), 1);
}

// P3 — NEW uuid + insertBeforeId found: insert AT the before index.
#[test]
fn behavioral_insert_before() {
    let mut workspaces = pairs(&[("w1", "E1"), ("w2", "E2")]);
    save_workspace(
        ("w9".to_string(), "E9".to_string()),
        None,
        Some("w2"),
        false,
        &mut workspaces,
        || {},
    );
    assert_eq!(
        workspaces,
        pairs(&[("w1", "E1"), ("w9", "E9"), ("w2", "E2")])
    );
}

// P4 — NEW uuid + insertAfterId found: insert at after+1.
#[test]
fn behavioral_insert_after() {
    let mut workspaces = pairs(&[("w1", "E1"), ("w2", "E2")]);
    save_workspace(
        ("w9".to_string(), "E9".to_string()),
        Some("w1"),
        None,
        false,
        &mut workspaces,
        || {},
    );
    assert_eq!(
        workspaces,
        pairs(&[("w1", "E1"), ("w9", "E9"), ("w2", "E2")])
    );
}

// P5 — NEW uuid + no ids: push (append).
#[test]
fn behavioral_push() {
    let mut workspaces = pairs(&[("w1", "E1")]);
    save_workspace(
        ("w9".to_string(), "E9".to_string()),
        None,
        None,
        false,
        &mut workspaces,
        || {},
    );
    assert_eq!(workspaces, pairs(&[("w1", "E1"), ("w9", "E9")]));
}

// P6 — EXISTING uuid + insertBeforeId: REPLACE WINS (the index leg
// is the FIRST branch — the insert ids are irrelevant).
#[test]
fn behavioral_replace_beats_insert() {
    let mut workspaces = pairs(&[("w1", "E1"), ("w2", "E2")]);
    save_workspace(
        ("w1".to_string(), "E1x".to_string()),
        None,
        Some("w2"),
        false,
        &mut workspaces,
        || {},
    );
    assert_eq!(workspaces, pairs(&[("w1", "E1x"), ("w2", "E2")]));
}

// P7 — insertBeforeId = "": FALSY in JS -> absent (the filter gate);
// falls through to push.
#[test]
fn behavioral_empty_before_falsy() {
    let mut workspaces = pairs(&[("w1", "E1")]);
    save_workspace(
        ("w9".to_string(), "E9".to_string()),
        None,
        Some(""),
        false,
        &mut workspaces,
        || {},
    );
    assert_eq!(workspaces, pairs(&[("w1", "E1"), ("w9", "E9")]));
}

// P8 — insertBeforeId NOT found + insertAfterId found: the
// insertAfter branch (the before leg falls through on the miss).
#[test]
fn behavioral_before_miss_after_hit() {
    let mut workspaces = pairs(&[("w1", "E1"), ("w2", "E2")]);
    save_workspace(
        ("w9".to_string(), "E9".to_string()),
        Some("w1"),
        Some("wX"),
        false,
        &mut workspaces,
        || {},
    );
    assert_eq!(
        workspaces,
        pairs(&[("w1", "E1"), ("w9", "E9"), ("w2", "E2")])
    );
}

// P9 — insertAfterId at the LAST position: splice(len, 0, x)
// APPENDS (insert-after-the-last == push).
#[test]
fn behavioral_after_last_append() {
    let mut workspaces = pairs(&[("w1", "E1"), ("w2", "E2")]);
    save_workspace(
        ("w9".to_string(), "E9".to_string()),
        Some("w2"),
        None,
        false,
        &mut workspaces,
        || {},
    );
    assert_eq!(
        workspaces,
        pairs(&[("w1", "E1"), ("w2", "E2"), ("w9", "E9")])
    );
}

// P10 — propagate EXACTLY ONCE (the order — propagate LAST, after
// the mutation — is structural in the port + witnessed by probe P10;
// the Rust test pins the call count + the final state).
#[test]
fn behavioral_propagate_once() {
    let mut workspaces = pairs(&[("w1", "E1")]);
    let calls = Cell::new(0u32);
    save_workspace(
        ("w9".to_string(), "E9".to_string()),
        None,
        None,
        false,
        &mut workspaces,
        || calls.set(calls.get() + 1),
    );
    assert_eq!(calls.get(), 1);
    assert_eq!(workspaces, pairs(&[("w1", "E1"), ("w9", "E9")]));
}

// P11 — EMPTY cache + new uuid + no ids: push onto empty.
#[test]
fn behavioral_empty_cache_push() {
    let mut workspaces: Vec<(String, String)> = Vec::new();
    save_workspace(
        ("w1".to_string(), "E1".to_string()),
        None,
        None,
        false,
        &mut workspaces,
        || {},
    );
    assert_eq!(workspaces, pairs(&[("w1", "E1")]));
}

// P12 — BOTH insert ids found + uuid NEW: insertBefore WINS (the
// else-if order: before before after).
#[test]
fn behavioral_before_beats_after() {
    let mut workspaces = pairs(&[("w1", "E1"), ("w2", "E2")]);
    save_workspace(
        ("w9".to_string(), "E9".to_string()),
        Some("w2"),
        Some("w1"),
        false,
        &mut workspaces,
        || {},
    );
    assert_eq!(
        workspaces,
        pairs(&[("w9", "E9"), ("w1", "E1"), ("w2", "E2")])
    );
}
