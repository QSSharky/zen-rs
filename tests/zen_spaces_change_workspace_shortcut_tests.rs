// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `change_workspace_shortcut` —
// zen/spaces/manager_getters.rs (B405); original
// src/zen/spaces/ZenSpaceManager.mjs:3324-3346 (Q2771). Pins from
// probe b405_probe.js 53/53 (CS1-CS13; Node v24 host-language
// reimplementation; NOT original-code runs). The indexOf COLLAPSE
// (reorder_workspace B385 precedent): the active workspace is the
// position-by-uuid, -1 when absent. The wrap leg keeps the JS %
// sign semantics; len == 0 → undefined on BOTH legs. QUIRKS
// (recorded, NOT fixed): the negative wrapped target → None; the
// extreme i64 offsets — recorded divergence.
use rewritten_rust::zen::spaces::{change_workspace_shortcut, Workspace, WorkspaceChangeOptions};
use std::cell::RefCell;

fn ws(uuid: &str) -> Workspace {
    Workspace {
        uuid: uuid.to_string(),
        container_tab_id: 0,
    }
}

fn w3() -> Vec<Workspace> {
    vec![ws("w0"), ws("w1"), ws("w2")]
}

type Cap = RefCell<Vec<(Option<String>, Vec<WorkspaceChangeOptions>)>>;

fn run(
    cap: &Cap,
    offset: i64,
    while_scrolling: bool,
    disable_wrap: bool,
    workspaces: &[Workspace],
    active: Option<&str>,
    wrap: bool,
) -> Option<String> {
    change_workspace_shortcut(
        offset,
        while_scrolling,
        disable_wrap,
        workspaces,
        active,
        wrap,
        |next, opts| {
            cap.borrow_mut()
                .push((next.map(|w| w.uuid.clone()), opts.to_vec()));
            next.map(|w| w.uuid.clone())
        },
    )
}

fn cap_uuid(cap: &Cap) -> Option<String> {
    cap.borrow().first().map(|(uuid, _)| uuid.clone()).flatten()
}

fn cap_opts(cap: &Cap) -> Vec<WorkspaceChangeOptions> {
    cap.borrow()
        .first()
        .map(|(_, opts)| opts.clone())
        .unwrap_or_default()
}

#[test]
fn unit_default_offset_forward() {
    // CS1: offset=1 (the JS default) → active+1; the answer passes
    // through (R generic — the Q2724 precedent).
    let cap = Cap::new(Vec::new());
    let workspaces = w3();
    let answer = run(&cap, 1, false, false, &workspaces, Some("w0"), true);
    assert_eq!(cap_uuid(&cap), Some("w1".to_string()));
    assert_eq!(answer, Some("w1".to_string()));
}

#[test]
fn unit_negative_offset_backward() {
    // CS2: offset=-1 → active-1 (wrap enabled).
    let cap = Cap::new(Vec::new());
    let workspaces = w3();
    run(&cap, -1, false, false, &workspaces, Some("w1"), true);
    assert_eq!(cap_uuid(&cap), Some("w0".to_string()));
}

#[test]
fn unit_wrap_forward_last_to_first() {
    // CS3: wrap enabled, active=last, offset=1 → wrap to 0.
    let cap = Cap::new(Vec::new());
    let workspaces = w3();
    run(&cap, 1, false, false, &workspaces, Some("w2"), true);
    assert_eq!(cap_uuid(&cap), Some("w0".to_string()));
}

#[test]
fn unit_wrap_backward_first_to_last() {
    // CS4: wrap enabled, active=0, offset=-1 → wrap to last.
    let cap = Cap::new(Vec::new());
    let workspaces = w3();
    run(&cap, -1, false, false, &workspaces, Some("w0"), true);
    assert_eq!(cap_uuid(&cap), Some("w2".to_string()));
}

#[test]
fn unit_disable_wrap_clamps_both_ends() {
    // CS5: disableWrap=true → clamp (last stays last, 0 stays 0).
    let cap = Cap::new(Vec::new());
    let workspaces = w3();
    run(&cap, 1, false, true, &workspaces, Some("w2"), true);
    assert_eq!(cap_uuid(&cap), Some("w2".to_string()));
    let cap2 = Cap::new(Vec::new());
    run(&cap2, -1, false, true, &workspaces, Some("w0"), true);
    assert_eq!(cap_uuid(&cap2), Some("w0".to_string()));
}

#[test]
fn unit_no_wrap_flag_clamps() {
    // CS6: shouldWrapAroundNavigation=false → clamp regardless.
    let cap = Cap::new(Vec::new());
    let workspaces = w3();
    run(&cap, 1, false, false, &workspaces, Some("w2"), false);
    assert_eq!(cap_uuid(&cap), Some("w2".to_string()));
}

#[test]
fn unit_zero_offset_stays() {
    // CS7: offset=0 → target = active (no move).
    let cap = Cap::new(Vec::new());
    let workspaces = w3();
    run(&cap, 0, false, false, &workspaces, Some("w1"), true);
    assert_eq!(cap_uuid(&cap), Some("w1".to_string()));
}

#[test]
fn unit_options_while_scrolling_verbatim() {
    // CS8: the options object { whileScrolling } — the port BUILDS
    // it (the B115/B118 literal precedent); the other two fields
    // ABSENT → false.
    let cap = Cap::new(Vec::new());
    let workspaces = w3();
    run(&cap, 1, true, false, &workspaces, Some("w0"), true);
    let opts = cap_opts(&cap);
    assert_eq!(opts.len(), 1);
    assert!(opts[0].while_scrolling);
    assert!(!opts[0].on_init);
    assert!(!opts[0].always_change);
    let cap2 = Cap::new(Vec::new());
    run(&cap2, 1, false, false, &workspaces, Some("w0"), true);
    assert!(!cap_opts(&cap2)[0].while_scrolling);
}

#[test]
fn unit_ghost_active_index_minus_one() {
    // CS9 (QUIRK): the active id NOT in the list → indexOf -1 →
    // (-1+1+3)%3 = 0 → workspaces[0].
    let cap = Cap::new(Vec::new());
    let workspaces = w3();
    run(&cap, 1, false, false, &workspaces, Some("ghost"), true);
    assert_eq!(cap_uuid(&cap), Some("w0".to_string()));
}

#[test]
fn unit_absent_active_index_minus_one() {
    // CS9b: active_workspace_id None (no active workspace) → the
    // same -1 collapse → wrap target 0.
    let cap = Cap::new(Vec::new());
    let workspaces = w3();
    run(&cap, 1, false, false, &workspaces, None, true);
    assert_eq!(cap_uuid(&cap), Some("w0".to_string()));
}

#[test]
fn unit_big_negative_offset_wrap_stays_negative() {
    // CS10 (QUIRK): JS % keeps the DIVIDEND's sign — (-5+3)%3 = -2
    // → workspaces[-2] = undefined → the seam receives None.
    let cap = Cap::new(Vec::new());
    let workspaces = w3();
    let answer = run(&cap, -5, false, false, &workspaces, Some("w0"), true);
    assert_eq!(cap_uuid(&cap), None);
    assert_eq!(answer, None);
}

#[test]
fn unit_empty_list_both_legs_undefined() {
    // CS11 (QUIRK): len == 0 — the clamp leg lands on 0 → undefined;
    // the wrap leg → NaN → undefined. BOTH seams receive None.
    let cap = Cap::new(Vec::new());
    let empty: Vec<Workspace> = vec![];
    run(&cap, 1, false, false, &empty, Some("x"), false);
    assert_eq!(cap_uuid(&cap), None);
    let cap2 = Cap::new(Vec::new());
    run(&cap2, 1, false, false, &empty, Some("x"), true);
    assert_eq!(cap_uuid(&cap2), None);
}

#[test]
fn unit_big_offset_wrap_reduces() {
    // CS12: wrap at offset=5, len=3: (1+5+3)%3 = 0.
    let cap = Cap::new(Vec::new());
    let workspaces = w3();
    run(&cap, 5, false, false, &workspaces, Some("w1"), true);
    assert_eq!(cap_uuid(&cap), Some("w0".to_string()));
}

#[test]
fn unit_answer_passes_through() {
    // CS1b: the seam answer passes through UNCHANGED (R generic —
    // a distinct marker proves the passthrough).
    let cap = Cap::new(Vec::new());
    let workspaces = w3();
    let answer = change_workspace_shortcut(
        1,
        false,
        false,
        &workspaces,
        Some("w0"),
        true,
        |_next, _opts| "MARKER",
    );
    assert_eq!(answer, "MARKER");
    assert_eq!(cap.borrow().len(), 0);
}

#[test]
fn unit_purity_repeated_calls_stable() {
    // Purity: two identical calls → identical captured legs.
    let cap1 = Cap::new(Vec::new());
    let cap2 = Cap::new(Vec::new());
    let workspaces = w3();
    let first = run(&cap1, 1, true, false, &workspaces, Some("w2"), true);
    let second = run(&cap2, 1, true, false, &workspaces, Some("w2"), true);
    assert_eq!(first, second);
    assert_eq!(*cap1.borrow(), *cap2.borrow());
}
