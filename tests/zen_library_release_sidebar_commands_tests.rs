// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B236 (2026-12-27): backs queue Q1379 releaseSidebarCommands --
// original src/zen/library/ZenLibrary.mjs:869. Ground truth: probe
// b236_probe.js 25/25 (pins P4.1-P4.6). The sibling (Q1378
// holdSidebarCommands) is covered by
// zen_library_hold_sidebar_commands_tests.rs. Complexity 6 <= 20 --
// the floor-7 test set (the GOAL section 3 rule); the pins fold
// 1:1 plus t7 (the attr-literal witness). State: Rc<RefCell> leg
// logs (bind-first for EVERY closure capture -- the E0597 lesson,
// b235).
#![forbid(unsafe_code)]
use rewritten_rust::zen::library::{hold_sidebar_commands, release_sidebar_commands};
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn state() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

// P4.1: a list of two -> removeAttribute twice IN ORDER; the return
// is the EMPTY list (the :873 reset).
#[test]
fn t1_removes_in_order() {
    let log = state();
    let out = release_sidebar_commands(&[11, 22], {
        let l = log.clone();
        move |c: u64, a: &'static str| {
            l.borrow_mut().push(format!("rm({}, {})", c, a));
        }
    });
    assert!(out.is_empty(), "t1 empty return");
    let snap = log.borrow();
    assert_eq!(
        *snap,
        vec![
            "rm(11, disabled)".to_string(),
            "rm(22, disabled)".to_string()
        ],
        "t1 order+attr"
    );
}

// P4.2: the empty list -> legs ZERO; returns [].
#[test]
fn t2_empty_list_noop() {
    let log = state();
    let out = release_sidebar_commands(&[], {
        let l = log.clone();
        move |_c: u64, _a: &'static str| {
            l.borrow_mut().push("rm".to_string());
        }
    });
    assert!(out.is_empty(), "t2 empty return");
    let snap = log.borrow();
    assert!(snap.is_empty(), "t2 legs silent");
}

// P4.3: UNCONDITIONAL removal -- the leg runs once per entry with
// no state check (the asymmetry vs hold, recorded NOT fixed); dups
// ride (one leg call per entry).
#[test]
fn t3_unconditional_removal() {
    let log = state();
    release_sidebar_commands(&[7, 7, 7], {
        let l = log.clone();
        move |_c: u64, _a: &'static str| {
            l.borrow_mut().push("rm".to_string());
        }
    });
    let snap = log.borrow();
    assert_eq!(snap.len(), 3, "t3 one leg call per entry (dupes ride)");
}

// t4 (pair contract, cross-bin witness): hold's collected output
// feeds release's input EXACTLY -- the same handles in the same
// order come back out as removals; release returns [].
#[test]
fn t4_roundtrip_pair_contract() {
    let log = state();
    let collected = hold_sidebar_commands(
        move |id: &'static str| {
            if id == "cmd_zenToggleSidebar" {
                Some(101)
            } else {
                Some(202)
            }
        },
        move |_c: u64, _a: &'static str| false,
        move |_c: u64, _a: &'static str, _v: &'static str| {},
    );
    let out = release_sidebar_commands(&collected, {
        let l = log.clone();
        move |c: u64, _a: &'static str| {
            l.borrow_mut().push(format!("rm({})", c));
        }
    });
    assert!(out.is_empty(), "t4 reset");
    let snap = log.borrow();
    assert_eq!(
        *snap,
        vec!["rm(101)".to_string(), "rm(202)".to_string()],
        "t4 hold output rides unchanged"
    );
}

// P4.5: handle 0 in the list is REAL -- it rides to the leg (the
// B358 I10 precedent).
#[test]
fn t5_zero_handle_rides() {
    let log = state();
    release_sidebar_commands(&[0], {
        let l = log.clone();
        move |c: u64, a: &'static str| {
            l.borrow_mut().push(format!("rm({}, {})", c, a));
        }
    });
    let snap = log.borrow();
    assert_eq!(*snap, vec!["rm(0, disabled)".to_string()], "t5 zero rides");
}

// P4.6: PURE -- two identical runs produce equal logs.
#[test]
fn t6_pure() {
    let run = || {
        let log = state();
        let l = log.clone();
        release_sidebar_commands(&[1, 2], move |c: u64, _a: &'static str| {
            l.borrow_mut().push(format!("rm({})", c));
        });
        let snap = log.borrow();
        snap.clone()
    };
    assert_eq!(run(), run(), "t6 determinism");
}

// t7 (7th floor witness): the attr literal is the VERBATIM
// «disabled» on EVERY entry (pinned so it never drifts).
#[test]
fn t7_attr_verbatim_every_entry() {
    let log = state();
    release_sidebar_commands(&[1, 2, 3], {
        let l = log.clone();
        move |_c: u64, a: &'static str| {
            l.borrow_mut().push(a.to_string());
        }
    });
    let snap = log.borrow();
    assert_eq!(
        *snap,
        vec![
            "disabled".to_string(),
            "disabled".to_string(),
            "disabled".to_string()
        ],
        "t7 attr verbatim x3"
    );
}
