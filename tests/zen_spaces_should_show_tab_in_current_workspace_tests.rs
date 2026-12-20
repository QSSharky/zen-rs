// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `should_show_tab_in_current_workspace` —
// zen/spaces/manager_getters.rs (B405); original
// src/zen/spaces/ZenSpaceManager.mjs:2597-2605 (Q2745). Pins from
// probe b405_probe.js 53/53 (SW1-SW6; Node v24 host-language
// reimplementation; NOT original-code runs). The port is the
// FORWARDER to the Q2747 DONE `_should_show_tab`: the current-
// workspace facts (uuid + containerTabId) and the getWorkspaces()
// snapshot (container_tab_ids) arrive as HOST-extracted parameters;
// the delegate gates (glance/closing/essential/container/uuid) are
// exercised THROUGH the forward here. QUIRK (recorded, NOT fixed):
// the JS `.uuid` on a MISSING cached workspace throws — host-side.
use rewritten_rust::zen::spaces::should_show_tab_in_current_workspace;
use std::cell::RefCell;

type MoveLog = RefCell<Vec<(u64, String)>>;

fn call(
    tab: u64,
    workspace_uuid: &str,
    container_id: Option<&str>,
    is_essential: bool,
    tab_workspace_id: Option<&str>,
    tab_context_id: Option<&str>,
    is_glance_tab: bool,
    is_closing: bool,
    container_specific: bool,
    container_tab_ids: &[i64],
    move_log: &MoveLog,
) -> bool {
    should_show_tab_in_current_workspace(
        tab,
        workspace_uuid,
        container_id,
        is_essential,
        tab_workspace_id,
        tab_context_id,
        is_glance_tab,
        is_closing,
        container_specific,
        container_tab_ids,
        |tab_handle, uuid| move_log.borrow_mut().push((tab_handle, uuid.to_string())),
    )
}

#[test]
fn unit_glance_gate_first_true() {
    // SW1/SW3: the glance gate is FIRST — true even while closing.
    let log = MoveLog::new(Vec::new());
    let answer = call(
        7,
        "ws-a",
        None,
        false,
        Some("ws-a"),
        Some("0"),
        true,
        true,
        false,
        &[],
        &log,
    );
    assert!(answer);
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_closing_gate_false() {
    // SW2: a closing tab NEVER shows (issue #10666).
    let log = MoveLog::new(Vec::new());
    let answer = call(
        7,
        "ws-a",
        None,
        false,
        Some("ws-a"),
        Some("0"),
        false,
        true,
        false,
        &[],
        &log,
    );
    assert!(!answer);
}

#[test]
fn unit_essential_without_container_specific_true() {
    // SW4: !containerSpecificEssentials → show ALL essentials.
    let log = MoveLog::new(Vec::new());
    let answer = call(
        7,
        "ws-a",
        Some("42"),
        true,
        Some("ws-a"),
        Some("43"),
        false,
        false,
        false,
        &[42],
        &log,
    );
    assert!(answer);
}

#[test]
fn unit_essential_container_match_true() {
    // SW5: the container_id TRUTHY gate + the match leg — the
    // forwarded container_id ("42") meets the tab context "42".
    let log = MoveLog::new(Vec::new());
    let answer = call(
        7,
        "ws-a",
        Some("42"),
        true,
        Some("ws-a"),
        Some("42"),
        false,
        false,
        true,
        &[42],
        &log,
    );
    assert!(answer);
}

#[test]
fn unit_essential_container_mismatch_false() {
    // SW5b: the mismatch leg — false, NO move seam.
    let log = MoveLog::new(Vec::new());
    let answer = call(
        7,
        "ws-a",
        Some("42"),
        true,
        Some("ws-a"),
        Some("43"),
        false,
        false,
        true,
        &[42],
        &log,
    );
    assert!(!answer);
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_essential_no_container_zero_context_true() {
    // SW6: the no-container leg — container_id None (falsy) +
    // context "0" → true (the ?? "0" default leg).
    let log = MoveLog::new(Vec::new());
    let answer = call(
        7,
        "ws-a",
        None,
        true,
        Some("ws-a"),
        Some("0"),
        false,
        false,
        true,
        &[42],
        &log,
    );
    assert!(answer);
}

#[test]
fn unit_essential_no_container_membership_hit_false() {
    // SW6b: the no-container leg — context "42" IS a member of the
    // container_tab_ids snapshot → the some() leg → false.
    let log = MoveLog::new(Vec::new());
    let answer = call(
        7,
        "ws-a",
        None,
        true,
        Some("ws-a"),
        Some("42"),
        false,
        false,
        true,
        &[42],
        &log,
    );
    assert!(!answer);
}

#[test]
fn unit_non_essential_uuid_match_true() {
    // SW1b: the strict string compare — tab_workspace_id == the
    // FORWARDED current-workspace uuid → true.
    let log = MoveLog::new(Vec::new());
    let answer = call(
        7,
        "ws-a",
        None,
        false,
        Some("ws-a"),
        Some("0"),
        false,
        false,
        false,
        &[],
        &log,
    );
    assert!(answer);
}

#[test]
fn unit_non_essential_uuid_mismatch_false() {
    // SW1c: the mismatch → false, NO move seam.
    let log = MoveLog::new(Vec::new());
    let answer = call(
        7,
        "ws-a",
        None,
        false,
        Some("ws-b"),
        Some("0"),
        false,
        false,
        false,
        &[],
        &log,
    );
    assert!(!answer);
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_non_essential_no_workspace_id_seam_fires() {
    // SW1d: the absent tab-workspace-id leg — the move seam fires
    // with (tab, the FORWARDED uuid) + true.
    let log = MoveLog::new(Vec::new());
    let answer = call(
        7,
        "ws-a",
        None,
        false,
        None,
        Some("0"),
        false,
        false,
        false,
        &[],
        &log,
    );
    assert!(answer);
    assert_eq!(*log.borrow(), vec![(7, "ws-a".to_string())]);
}

#[test]
fn unit_essential_empty_container_id_falsy_leg() {
    // SW6c: the container_id Some("") FALSY gate (the B383
    // precedent) — the no-container leg fires (context "" → the
    // !tabContextId leg → true).
    let log = MoveLog::new(Vec::new());
    let answer = call(
        7,
        "ws-a",
        Some(""),
        true,
        Some("ws-a"),
        Some(""),
        false,
        false,
        true,
        &[42],
        &log,
    );
    assert!(answer);
}

#[test]
fn unit_purity_repeated_calls_stable() {
    // Purity: two identical calls → identical answers, zero drift.
    let log1 = MoveLog::new(Vec::new());
    let log2 = MoveLog::new(Vec::new());
    let first = call(
        7,
        "ws-a",
        None,
        false,
        None,
        Some("0"),
        false,
        false,
        false,
        &[],
        &log1,
    );
    let second = call(
        7,
        "ws-a",
        None,
        false,
        None,
        Some("0"),
        false,
        false,
        false,
        &[],
        &log2,
    );
    assert_eq!(first, second);
    assert_eq!(*log1.borrow(), *log2.borrow());
}
