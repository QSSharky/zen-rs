// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B385 (2026-12-20): backs queue Q2708 reorderWorkspace — original
// src/zen/spaces/ZenSpaceManager.mjs:1633-1668. Ground truth: probe
// b385_probe.js 12/12 (pins P1-P12). CARRIER: (uuid, entry) GENERIC
// pairs — the entry is OPAQUE (test T = String); the caller-owned
// cache rides as `&mut` (the save_workspace Q2699 B383 HOUSE
// precedent). PURE-mutation — the ONE seam (propagate) is recorded
// by a counter; the order witness: counter + FINAL state (the
// E0502-class lesson — the closure CANNOT capture the `&mut` list).
#![forbid(unsafe_code)]

// Clean-room unit under test: `reorder_workspace` — zen/spaces/
// manager_getters.rs. Порядок аргументов структурно повторяет
// сигнатуру порта (класс B270 закрыт).
use rewritten_rust::zen::spaces::reorder_workspace;
use std::cell::Cell;

/// Owned-shorthand helper: (uuid, entry) pairs.
fn pairs(items: &[(&str, &str)]) -> Vec<(String, String)> {
    items
        .iter()
        .map(|(uuid, entry)| ((*uuid).to_string(), (*entry).to_string()))
        .collect()
}

/// Entries-shorthand: the ordered entry list (the sort witness).
fn entries(workspaces: &[(String, String)]) -> Vec<&str> {
    workspaces.iter().map(|(_, entry)| entry.as_str()).collect()
}

// P1 — GUARD-FIRST: private=true with a valid id + position -> NO
// mutation, ZERO propagate calls (the guard beats everything).
#[test]
fn behavioral_guard_first() {
    let mut workspaces = pairs(&[("w0", "E0"), ("w1", "E1")]);
    let calls = Cell::new(0u32);
    reorder_workspace("w0", 1, true, &mut workspaces, || {
        calls.set(calls.get() + 1);
    });
    assert_eq!(entries(&workspaces), vec!["E0", "E1"]);
    assert_eq!(calls.get(), 0);
}

// P2 — uuid NOT FOUND: no mutation, zero propagate (the warn
// branch — DOCUMENTED; content untouched).
#[test]
fn behavioral_not_found() {
    let mut workspaces = pairs(&[("w0", "E0"), ("w1", "E1")]);
    let calls = Cell::new(0u32);
    reorder_workspace("zz", 0, false, &mut workspaces, || {
        calls.set(calls.get() + 1);
    });
    assert_eq!(entries(&workspaces), vec!["E0", "E1"]);
    assert_eq!(calls.get(), 0);
}

// P3 — new_position = -1: REJECTED (the < 0 leg; no mutation, zero
// propagate).
#[test]
fn behavioral_negative_position() {
    let mut workspaces = pairs(&[("w0", "E0"), ("w1", "E1")]);
    let calls = Cell::new(0u32);
    reorder_workspace("w0", -1, false, &mut workspaces, || {
        calls.set(calls.get() + 1);
    });
    assert_eq!(entries(&workspaces), vec!["E0", "E1"]);
    assert_eq!(calls.get(), 0);
}

// P4 — new_position == length (the >= boundary): REJECTED (the
// bounds check runs against the ORIGINAL length BEFORE the removal).
#[test]
fn behavioral_at_length() {
    let mut workspaces = pairs(&[("w0", "E0"), ("w1", "E1")]);
    let calls = Cell::new(0u32);
    reorder_workspace("w0", 2, false, &mut workspaces, || {
        calls.set(calls.get() + 1);
    });
    assert_eq!(entries(&workspaces), vec!["E0", "E1"]);
    assert_eq!(calls.get(), 0);
}

// P5 — new_position == length-1 (the VALID boundary): the element
// moves to the END (after the removal, len-1 is the append slot).
// [A,B,C,D] cur=0 new=3 -> [B,C,D,A] + ONE propagate.
#[test]
fn behavioral_boundary_append() {
    let mut workspaces = pairs(&[("w0", "A"), ("w1", "B"), ("w2", "C"), ("w3", "D")]);
    let calls = Cell::new(0u32);
    reorder_workspace("w0", 3, false, &mut workspaces, || {
        calls.set(calls.get() + 1);
    });
    assert_eq!(entries(&workspaces), vec!["B", "C", "D", "A"]);
    assert_eq!(calls.get(), 1);
}

// P6 — forward move: [A,B,C,D] cur=0 new=2 -> remove -> [B,C,D],
// insert at 2 -> [B,C,A,D] + ONE propagate.
#[test]
fn behavioral_forward_move() {
    let mut workspaces = pairs(&[("w0", "A"), ("w1", "B"), ("w2", "C"), ("w3", "D")]);
    let calls = Cell::new(0u32);
    reorder_workspace("w0", 2, false, &mut workspaces, || {
        calls.set(calls.get() + 1);
    });
    assert_eq!(entries(&workspaces), vec!["B", "C", "A", "D"]);
    assert_eq!(calls.get(), 1);
}

// P7 — NO-OP move (cur == new): the remove+insert is net-zero
// (content-identical) and the guard SKIPS BOTH the cache write and
// the propagate (ZERO calls).
#[test]
fn behavioral_noop() {
    let mut workspaces = pairs(&[("w0", "A"), ("w1", "B"), ("w2", "C"), ("w3", "D")]);
    let calls = Cell::new(0u32);
    reorder_workspace("w1", 1, false, &mut workspaces, || {
        calls.set(calls.get() + 1);
    });
    assert_eq!(entries(&workspaces), vec!["A", "B", "C", "D"]);
    assert_eq!(calls.get(), 0);
}

// P8 — backward move: [A,B,C,D] cur=3 new=1 -> remove -> [A,B,C],
// insert at 1 -> [A,D,B,C] + ONE propagate.
#[test]
fn behavioral_backward_move() {
    let mut workspaces = pairs(&[("w0", "A"), ("w1", "B"), ("w2", "C"), ("w3", "D")]);
    let calls = Cell::new(0u32);
    reorder_workspace("w3", 1, false, &mut workspaces, || {
        calls.set(calls.get() + 1);
    });
    assert_eq!(entries(&workspaces), vec!["A", "D", "B", "C"]);
    assert_eq!(calls.get(), 1);
}

// P9 — SINGLE-element list: [A] cur=0 new=0 -> the no-op path,
// ZERO propagate, content [A] (the len-1 boundary: new=1 is
// rejected by the >= length leg — P4 covers the leg).
#[test]
fn behavioral_single_noop() {
    let mut workspaces = pairs(&[("w0", "A")]);
    let calls = Cell::new(0u32);
    reorder_workspace("w0", 0, false, &mut workspaces, || {
        calls.set(calls.get() + 1);
    });
    assert_eq!(entries(&workspaces), vec!["A"]);
    assert_eq!(calls.get(), 0);
}

// P10 — the propagate fires EXACTLY ONCE (the counter; a normal
// forward move) — the seam-call discipline (the B383 P10 analogue).
#[test]
fn behavioral_exactly_once() {
    let mut workspaces = pairs(&[("w0", "A"), ("w1", "B"), ("w2", "C")]);
    let calls = Cell::new(0u32);
    reorder_workspace("w0", 2, false, &mut workspaces, || {
        calls.set(calls.get() + 1);
    });
    assert_eq!(calls.get(), 1);
    assert_eq!(entries(&workspaces), vec!["B", "C", "A"]);
}

// P11 — DUPLICATE uuids: the FIRST match wins (the find+indexOf
// collapse — the object identity is unrepresentable with the opaque
// entry; observationally identical): [["X","a"],["X","b"]] cur=0
// new=1 -> remove idx0 -> [["X","b"]], insert at 1 ->
// [["X","b"],["X","a"]] + ONE propagate (0 !== 1).
#[test]
fn behavioral_duplicate_uuid_first_wins() {
    let mut workspaces = pairs(&[("X", "a"), ("X", "b")]);
    let calls = Cell::new(0u32);
    reorder_workspace("X", 1, false, &mut workspaces, || {
        calls.set(calls.get() + 1);
    });
    assert_eq!(entries(&workspaces), vec!["b", "a"]);
    assert_eq!(calls.get(), 1);
}

// P12 — ORDER: the mutation precedes the seam call — the E0502
// CLASS (B383 lesson): the closure CANNOT capture the `&mut` list
// (it would conflict with the `&mut` argument of the same value) —
// the counter + FINAL-STATE pattern; the order is witnessed
// STRUCTURALLY (the port calls propagate after the mutation) + via
// the probe (the JS mirror closure sees the mutated list).
// [A,B,C] cur=2 new=0 -> final [C,A,B] + ONE call.
#[test]
fn behavioral_mutation_before_propagate() {
    let mut workspaces = pairs(&[("w0", "A"), ("w1", "B"), ("w2", "C")]);
    let calls = Cell::new(0u32);
    reorder_workspace("w2", 0, false, &mut workspaces, || {
        calls.set(calls.get() + 1);
    });
    assert_eq!(entries(&workspaces), vec!["C", "A", "B"]);
    assert_eq!(calls.get(), 1);
}
