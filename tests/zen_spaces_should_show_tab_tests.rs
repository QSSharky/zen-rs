// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B387 (2026-12-20): backs queue Q2747 _shouldShowTab — original
// src/zen/spaces/ZenSpaceManager.mjs:2628-2674. Ground truth: probe
// b387_probe.js 12/12 (pins P1-P12). CARRIER: the minimal
// observable-reads slice &[i64] (the some()-filter reads ONLY
// containerTabId); the tab DOM reads ride as host-extracted values;
// the ONE seam: move_tab_to_workspace — the data-first shape (the
// u64 tab handle + the uuid; the seam parameter does NOT collide
// with the free fn — the B383/B385 lesson).
#![forbid(unsafe_code)]

// Clean-room unit under test: `_should_show_tab` — zen/spaces/
// manager_getters.rs (the leading underscore KEPT — the house
// convention, _should_change_to_tab precedent). Порядок аргументов
// структурно повторяет сигнатуру порта (класс B270 закрыт).
use rewritten_rust::zen::spaces::_should_show_tab;
use std::cell::Cell;
use std::cell::RefCell;

// P1 — the GLANCE gate: ALWAYS true (the FIRST gate — even while
// closing).
#[test]
fn behavioral_glance_gate() {
    let calls = Cell::new(0u32);
    assert!(_should_show_tab(
        7,
        "w1",
        None,
        false,
        None,
        None,
        true,
        true,
        false,
        &[],
        |_, _| calls.set(calls.get() + 1),
    ));
    assert_eq!(calls.get(), 0);
}

// P2 — the CLOSING gate (non-glance): NEVER show (issue #10666).
#[test]
fn behavioral_closing_gate() {
    assert!(!_should_show_tab(
        7,
        "w1",
        None,
        false,
        Some("w1"),
        Some("0"),
        false,
        true,
        false,
        &[],
        |_, _| {}
    ));
}

// P3 — essential + !containerSpecificEssentials: show ALL
// essentials.
#[test]
fn behavioral_essential_no_specific() {
    assert!(_should_show_tab(
        7,
        "w1",
        Some("5"),
        true,
        None,
        Some("0"),
        false,
        false,
        false,
        &[],
        |_, _| {}
    ));
}

// P4 — essential + specific + container Some("5") + ctx "5": the
// == match (two strings — ===).
#[test]
fn behavioral_essential_match() {
    assert!(_should_show_tab(
        7,
        "w1",
        Some("5"),
        true,
        None,
        Some("5"),
        false,
        false,
        true,
        &[],
        |_, _| {}
    ));
}

// P5 — essential + specific + container Some("5") + ctx "0": NO
// match -> false.
#[test]
fn behavioral_essential_mismatch() {
    assert!(!_should_show_tab(
        7,
        "w1",
        Some("5"),
        true,
        None,
        Some("0"),
        false,
        false,
        true,
        &[],
        |_, _| {}
    ));
}

// P6 — essential + specific + container None (the falsy gate) +
// ctx "0": the === "0" leg -> true.
#[test]
fn behavioral_essential_no_container_zero() {
    assert!(_should_show_tab(
        7,
        "w1",
        None,
        true,
        None,
        Some("0"),
        false,
        false,
        true,
        &[],
        |_, _| {}
    ));
}

// P7 — essential + specific + container None + ctx "" (the raw
// empty attribute — the ?? default does NOT fire on ""): the !ctx
// leg -> true.
#[test]
fn behavioral_essential_no_container_empty() {
    assert!(_should_show_tab(
        7,
        "w1",
        None,
        true,
        None,
        Some(""),
        false,
        false,
        true,
        &[],
        |_, _| {}
    ));
}

// P8 — essential + specific + container None + ctx "5" + the ids
// carry 5: some() -> !some -> false.
#[test]
fn behavioral_essential_in_container() {
    assert!(!_should_show_tab(
        7,
        "w1",
        None,
        true,
        None,
        Some("5"),
        false,
        false,
        true,
        &[5, 7],
        |_, _| {}
    ));
}

// P9 — essential + specific + container None + ctx "5" + the ids
// carry 7 only: !some -> true.
#[test]
fn behavioral_essential_not_in_container() {
    assert!(_should_show_tab(
        7,
        "w1",
        None,
        true,
        None,
        Some("5"),
        false,
        false,
        true,
        &[7],
        |_, _| {}
    ));
}

// P10 — essential + specific + container None + ctx "abc" (the
// NON-NUMERIC): the STRICT parse Err leg (the JS NaN leg: NaN === x
// is false -> !some -> TRUE).
#[test]
fn behavioral_essential_nan_ctx() {
    assert!(_should_show_tab(
        7,
        "w1",
        None,
        true,
        None,
        Some("abc"),
        false,
        false,
        true,
        &[5],
        |_, _| {}
    ));
}

// P11 — non-essential + tab_workspace_id "" (the Some("") FALSY leg
// — the B383 precedent): the seam FIRES with (tab, workspace_uuid)
// and true. (The null leg is structurally identical — the filter.)
#[test]
fn behavioral_empty_ws_id_seam() {
    let moves: RefCell<Vec<(u64, String)>> = RefCell::new(Vec::new());
    let shown = _should_show_tab(
        7,
        "w1",
        None,
        false,
        Some(""),
        Some("0"),
        false,
        false,
        false,
        &[],
        |t, uuid| moves.borrow_mut().push((t, uuid.to_string())),
    );
    assert!(shown);
    assert_eq!(moves.borrow().as_slice(), &[(7u64, "w1".to_string())][..]);
}

// P12 — non-essential + tab_workspace_id Some("w1") + uuid "w2":
// the STRICT compare mismatch -> false; the seam NOT called.
#[test]
fn behavioral_ws_id_mismatch() {
    let calls = Cell::new(0u32);
    assert!(!_should_show_tab(
        7,
        "w2",
        None,
        false,
        Some("w1"),
        Some("0"),
        false,
        false,
        false,
        &[],
        |_, _| calls.set(calls.get() + 1),
    ));
    assert_eq!(calls.get(), 0);
}
