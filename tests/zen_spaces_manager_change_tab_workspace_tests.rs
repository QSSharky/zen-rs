// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `async changeTabWorkspace(workspaceID)`
// — `src/zen/spaces/ZenSpaceManager.mjs:3364` (Q2774 — the
// move-pair half of B222; the sibling `adoptTabIntoSpace` (Q2717,
// :1822) is covered by
// zen_spaces_manager_adopt_tab_into_space_tests.rs). Citation:
// ZenSpaceManager.mjs:3364 — the queue row Q2774 (own line,
// exact, no range). Pins from probe b222_probe.js P2 (Node
// host-language reimplementation; NOT original-code runs).
// Complexity 14 ≤ 20 — the floor-7 test set (the GOAL §3 rule);
// CT1-CT9 pins fold into 8 tests.
use rewritten_rust::zen::spaces::{change_tab_workspace, Workspace};
use std::cell::RefCell;

fn two_workspaces() -> Vec<Workspace> {
    vec![
        Workspace {
            uuid: "w1".to_string(),
            container_tab_id: 0,
        },
        Workspace {
            uuid: "w2".to_string(),
            container_tab_id: 1,
        },
    ]
}

// CT1: the tabs ternary (:3365-3367) — multiselected TRUE ->
// the selectedTabs leg; FALSE -> the single-element wrap
// [contextTab] (the Q2719 precedent shape).
#[test]
fn ct1_tabs_ternary() {
    let mut moved_a: Vec<u64> = Vec::new();
    change_tab_workspace(
        "w1",
        true,
        42,
        || vec![10, 11],
        |_| Option::<u64>::None,
        |_| {},
        |tabs, _| moved_a.extend_from_slice(tabs),
        |_| 1,
        |_, _| {},
        &two_workspaces(),
        |_| {},
    );
    assert_eq!(moved_a, vec![10, 11]);
    let mut moved_b: Vec<u64> = Vec::new();
    change_tab_workspace(
        "w1",
        false,
        42,
        || vec![10, 11],
        |_| Option::<u64>::None,
        |_| {},
        |tabs, _| moved_b.extend_from_slice(tabs),
        |_| 1,
        |_, _| {},
        &two_workspaces(),
        |_| {},
    );
    assert_eq!(moved_b, vec![42]);
}

// CT2: the order get-hide-move (:3368-3369) and the element name
// VERBATIM "tabContextMenu".
#[test]
fn ct2_order_and_verbatim_name() {
    let seq = RefCell::new(Vec::<String>::new());
    change_tab_workspace(
        "w1",
        false,
        42,
        || vec![],
        |n| {
            seq.borrow_mut().push(format!("get{n}"));
            Some(7)
        },
        |el| seq.borrow_mut().push(format!("hide{el}")),
        |_, _| seq.borrow_mut().push("move".to_string()),
        |_| 1,
        |_, _| {},
        &two_workspaces(),
        |_| {},
    );
    assert_eq!(seq.borrow().join(","), "gettabContextMenu,hide7,move");
}

// CT3: the element leg None -> the hide SKIPPED (TOTAL — the port
// does not panic where the original would throw on the null
// deref; RECORDED); the move still runs (:3368-3369).
#[test]
fn ct3_missing_element_total_skip() {
    let mut hide = 0u32;
    let mut mv = 0u32;
    change_tab_workspace(
        "w1",
        false,
        42,
        || vec![],
        |_| Option::<u64>::None,
        |_| hide += 1,
        |_, _| mv += 1,
        |_| 1,
        |_, _| {},
        &two_workspaces(),
        |_| {},
    );
    assert_eq!(hide, 0);
    assert_eq!(mv, 1);
}

// CT4: the move receives (tabs, workspaceID) VERBATIM (:3369).
#[test]
fn ct4_move_args_verbatim() {
    let mut args = String::new();
    change_tab_workspace(
        "wX",
        false,
        55,
        || vec![],
        |_| Option::<u64>::None,
        |_| {},
        |tabs, id| {
            args = format!(
                "{}|{}",
                tabs.iter()
                    .map(|t| t.to_string())
                    .collect::<Vec<String>>()
                    .join(","),
                id
            );
        },
        |_| 1,
        |_, _| {},
        &two_workspaces(),
        |_| {},
    );
    assert_eq!(args, "55|wX");
}

// CT5: the last-selected record runs AFTER the move (:3369-3372);
// the glance leg receives the LAST tab; the record receives
// (workspaceID, the glance answer).
#[test]
fn ct5_record_after_move() {
    let seq = RefCell::new(Vec::<String>::new());
    change_tab_workspace(
        "w1",
        false,
        33,
        || vec![],
        |_| Option::<u64>::None,
        |_| {},
        |_, _| seq.borrow_mut().push("move".to_string()),
        |last| {
            let shown = match last {
                Some(t) => t.to_string(),
                None => "null".to_string(),
            };
            seq.borrow_mut().push(format!("glance{shown}"));
            77
        },
        |id, v| seq.borrow_mut().push(format!("last{id}:{v}")),
        &two_workspaces(),
        |_| {},
    );
    assert_eq!(seq.borrow().join(","), "move,glance33,lastw1:77");
}

// CT6: the empty tabs list -> tabs[length-1] is undefined in the
// original (the quirk); the port passes None into the glance leg
// (the host contract expects at least one tab; RECORDED).
#[test]
fn ct6_empty_list_glance_none() {
    let mut glance_arg: Option<Option<u64>> = None;
    change_tab_workspace(
        "w1",
        true,
        42,
        || vec![],
        |_| Option::<u64>::None,
        |_| {},
        |_, _| {},
        |last| {
            glance_arg = Some(last);
            1
        },
        |_, _| {},
        &two_workspaces(),
        |_| {},
    );
    assert_eq!(glance_arg, Some(None));
}

// CT7+CT8: the find by uuid runs IN the port (:3374-3376) — the
// not-found case passes None through; the found case passes the
// workspace (the change_workspace leg mirrors the Q2720 domain).
#[test]
fn ct7_find_passthrough() {
    // Not found:
    let mut arg_a: Option<Option<Workspace>> = None;
    change_tab_workspace(
        "wZZZ",
        false,
        42,
        || vec![],
        |_| Option::<u64>::None,
        |_| {},
        |_, _| {},
        |_| 1,
        |_, _| {},
        &two_workspaces(),
        |w| arg_a = Some(w),
    );
    assert_eq!(arg_a, Some(None));
    // Found:
    let mut arg_b_uuid = String::new();
    change_tab_workspace(
        "w2",
        false,
        42,
        || vec![],
        |_| Option::<u64>::None,
        |_| {},
        |_, _| {},
        |_| 1,
        |_, _| {},
        &two_workspaces(),
        |w| arg_b_uuid = w.map(|x| x.uuid).unwrap_or_default(),
    );
    assert_eq!(arg_b_uuid, "w2");
}

// CT9: PURE — two identical runs produce identical event logs
// (join-discipline, b208/b209).
#[test]
fn ct8_pure() {
    let p1 = RefCell::new(Vec::<String>::new());
    let p2 = RefCell::new(Vec::<String>::new());
    let run = |sink: &RefCell<Vec<String>>| {
        change_tab_workspace(
            "w1",
            false,
            33,
            || vec![],
            |_| Some(7),
            |el| sink.borrow_mut().push(format!("h{el}")),
            |tabs, id| {
                sink.borrow_mut().push(format!(
                    "m{}|{id}",
                    tabs.iter()
                        .map(|t| t.to_string())
                        .collect::<Vec<String>>()
                        .join("")
                ));
            },
            |last| {
                sink.borrow_mut().push(format!("g{}", last.unwrap_or(0)));
                33
            },
            |id, v| sink.borrow_mut().push(format!("l{id}:{v}")),
            &two_workspaces(),
            |w| {
                sink.borrow_mut()
                    .push(format!("c{}", w.map(|x| x.uuid).unwrap_or_default()))
            },
        );
    };
    run(&p1);
    run(&p2);
    assert_eq!(p1.borrow().join(","), p2.borrow().join(","));
    assert_eq!(p1.borrow().join(","), "h7,m33|w1,g33,lw1:33,cw1");
}
