// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B236 (2026-12-27): backs queue Q1378 holdSidebarCommands --
// original src/zen/library/ZenLibrary.mjs:857. Ground truth: probe
// b236_probe.js 25/25 (pins P3.1-P3.7). The sibling (Q1379
// releaseSidebarCommands) is covered by
// zen_library_release_sidebar_commands_tests.rs. Complexity
// 10 <= 20 -- the floor-7 test set (the GOAL section 3 rule); the
// pins fold 1:1. The VERBATIM id list (:849-852 -- the port-owned
// const) is witnessed by t4. State: Rc<RefCell> leg logs
// (bind-first for EVERY closure capture -- the E0597 lesson, b235;
// the FnMut legs are declared mut in the port signature -- the
// b235 E0596 lesson applied PROACTIVELY).
#![forbid(unsafe_code)]
use rewritten_rust::zen::library::hold_sidebar_commands;
use std::cell::RefCell;
use std::rc::Rc;

// VERBATIM witness literals (:849-852 -- pinned so they never
// drift; probe P3.4).
const CMD_ONE: &str = "cmd_zenToggleSidebar";
const CMD_TWO: &str = "cmd_zenToggleTabsOnRight";

type Ids = Rc<RefCell<Vec<String>>>;

fn ids_state() -> Ids {
    Rc::new(RefCell::new(Vec::new()))
}

fn token(log: &Ids, s: &str) {
    log.borrow_mut().push(s.to_string());
}

// P3.1: both commands fresh -> BOTH collected in the VERBATIM
// order; setAttribute twice with the VERBATIM pair.
#[test]
fn t1_both_fresh_collected() {
    let ids = ids_state();
    let out = hold_sidebar_commands(
        {
            let l = ids.clone();
            move |id: &'static str| {
                token(&l, id);
                Some(if id == CMD_ONE { 11 } else { 22 })
            }
        },
        {
            let l = ids.clone();
            move |c: u64, a: &'static str| {
                token(&l, &format!("has({}, {})", c, a));
                false
            }
        },
        {
            let l = ids.clone();
            move |c: u64, a: &'static str, v: &'static str| {
                token(&l, &format!("set({}, {}, {})", c, a, v));
            }
        },
    );
    assert_eq!(out, vec![11, 22], "t1 collected order");
    let snap = ids.borrow();
    assert_eq!(
        *snap,
        vec![
            CMD_ONE.to_string(),
            "has(11, disabled)".to_string(),
            "set(11, disabled, true)".to_string(),
            CMD_TWO.to_string(),
            "has(22, disabled)".to_string(),
            "set(22, disabled, true)".to_string(),
        ],
        "t1 full leg sequence"
    );
}

// P3.2: the null command -> SKIPPED; hasAttribute NEVER runs on it.
#[test]
fn t2_null_command_skipped() {
    let ids = ids_state();
    let out = hold_sidebar_commands(
        {
            let l = ids.clone();
            move |id: &'static str| {
                token(&l, id);
                if id == CMD_ONE {
                    None
                } else {
                    Some(22)
                }
            }
        },
        {
            let l = ids.clone();
            move |c: u64, _a: &'static str| {
                token(&l, &format!("has({})", c));
                false
            }
        },
        {
            let l = ids.clone();
            move |c: u64, _a: &'static str, _v: &'static str| {
                token(&l, &format!("set({})", c));
            }
        },
    );
    assert_eq!(out, vec![22], "t2 only second collected");
    let snap = ids.borrow();
    assert_eq!(
        *snap,
        vec![
            CMD_ONE.to_string(),
            CMD_TWO.to_string(),
            "has(22)".to_string(),
            "set(22)".to_string(),
        ],
        "t2 null never touched by has/set"
    );
}

// P3.3: an already-disabled command -> NO set, NO collect.
#[test]
fn t3_already_disabled_skipped() {
    let ids = ids_state();
    let out = hold_sidebar_commands(
        move |id: &'static str| Some(if id == CMD_ONE { 11 } else { 22 }),
        move |c: u64, _a: &'static str| c == 11,
        {
            let l = ids.clone();
            move |c: u64, _a: &'static str, _v: &'static str| {
                token(&l, &format!("set({})", c));
            }
        },
    );
    assert_eq!(out, vec![22], "t3 only fresh collected");
    let snap = ids.borrow();
    assert_eq!(*snap, vec!["set(22)".to_string()], "t3 no set on disabled");
}

// P3.4: the ids ride VERBATIM in list order (:849-852).
#[test]
fn t4_ids_verbatim_order() {
    let ids = ids_state();
    hold_sidebar_commands(
        {
            let l = ids.clone();
            move |id: &'static str| {
                token(&l, id);
                None
            }
        },
        move |_c: u64, _a: &'static str| false,
        move |_c: u64, _a: &'static str, _v: &'static str| {},
    );
    let snap = ids.borrow();
    assert_eq!(
        *snap,
        vec![CMD_ONE.to_string(), CMD_TWO.to_string()],
        "t4 verbatim list order"
    );
}

// P3.5: MIXED state (first disabled, second fresh) -> only second.
#[test]
fn t5_mixed_state() {
    let out = hold_sidebar_commands(
        move |id: &'static str| Some(if id == CMD_ONE { 11 } else { 22 }),
        move |c: u64, _a: &'static str| c == 11,
        move |_c: u64, _a: &'static str, _v: &'static str| {},
    );
    assert_eq!(out, vec![22], "t5 mixed -> only fresh");
}

// P3.6: the RESET-before-loop quirk (:858) -- each call returns a
// FRESH list (a re-hold REPLACES, never accumulates).
#[test]
fn t6_reset_replaces() {
    let first = hold_sidebar_commands(
        move |_id: &'static str| Some(5),
        move |_c: u64, _a: &'static str| false,
        move |_c: u64, _a: &'static str, _v: &'static str| {},
    );
    let second = hold_sidebar_commands(
        move |_id: &'static str| Some(5),
        move |_c: u64, _a: &'static str| false,
        move |_c: u64, _a: &'static str, _v: &'static str| {},
    );
    assert_eq!(first, vec![5, 5], "t6 first fresh");
    assert_eq!(second, vec![5, 5], "t6 second fresh");
    assert_eq!(second.len(), 2, "t6 no accumulation");
}

// P3.7: PURE -- two identical runs produce equal outputs.
#[test]
fn t7_pure() {
    let run = || {
        hold_sidebar_commands(
            move |id: &'static str| Some(if id == CMD_ONE { 1 } else { 2 }),
            move |_c: u64, _a: &'static str| false,
            move |_c: u64, _a: &'static str, _v: &'static str| {},
        )
    };
    assert_eq!(run(), run(), "t7 determinism");
}
