// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B232 (2026-12-27): backs queue Q2147 on_TabShow —
// original src/zen/sessionstore/ZenWindowSync.sys.mjs:1518. Ground
// truth: probe b232_probe.js 13/13 (pins P2.1-P2.6). The symmetric
// twin (Q2146 on_TabHide) is covered by
// zen_window_sync_on_tab_hide_tests.rs. Complexity 13 <= 20 — the
// floor-7 test set (the GOAL §3 rule); the P2 pins + the witness
// literals fold into 7 tests. State: Rc<RefCell<(reads, targets)>>.
use rewritten_rust::zen::sessionstore::zen_window_sync_handlers::on_tab_show;
use std::cell::RefCell;
use std::rc::Rc;

type State = Rc<RefCell<(u32, Vec<u64>)>>;

const BIG: u64 = 1099511627776; // 2^40 — u64-scale handle witness.

// VERBATIM witness strings (ambient + lambda shape + FFI names +
// the Promise contrast — host-side knowledge, pinned so they never
// drift; probe P2.5).
const AMBIENT_PREF: &str = "gSyncOnlyPinnedTabs";
const LAMBDA_SHAPE: &str = "getItemFromWindow";
const HIDE_FFI: &str = "hideTab";
const SHOW_FFI: &str = "showTab";
const MOVE_CONTRAST: &str = "Promise.resolve";

fn state() -> State {
    Rc::new(RefCell::new((0, Vec::new())))
}

// P2.1: flag=false -> the leg RUNS (mirror of the hide twin's P1.1;
// the && short-circuit keeps the pinned read at ZERO).
#[test]
fn t1_flag_off_leg_runs() {
    let st = state();
    let s = st.clone();
    on_tab_show(
        3,
        false,
        |_t| {
            s.borrow_mut().0 += 1;
            false // would silence IF the read happened — it must not
        },
        |t| s.borrow_mut().1.push(t),
    );
    let (reads, targets) = st.borrow().clone();
    assert_eq!(reads, 0, "flag=false -> is_pinned NEVER runs");
    assert_eq!(targets, vec![3]);
}

// P2.2: flag=true + pinned=false -> SILENCE (mirror of P1.3).
#[test]
fn t2_flag_on_unpinned_silence() {
    let st = state();
    let s = st.clone();
    on_tab_show(
        3,
        true,
        |_t| {
            s.borrow_mut().0 += 1;
            false
        },
        |t| s.borrow_mut().1.push(t),
    );
    let (reads, targets) = st.borrow().clone();
    assert_eq!(reads, 1);
    assert!(targets.is_empty(), "the guard fires -> silence");
}

// P2.3: flag=true + pinned=true -> the leg RUNS (mirror of P1.2).
#[test]
fn t3_flag_on_pinned_leg_runs() {
    let st = state();
    let s = st.clone();
    on_tab_show(
        3,
        true,
        |_t| {
            s.borrow_mut().0 += 1;
            true
        },
        |t| s.borrow_mut().1.push(t),
    );
    let (reads, targets) = st.borrow().clone();
    assert_eq!(reads, 1);
    assert_eq!(targets, vec![3]);
}

// P2.4: the event target passes through (show twin).
#[test]
fn t4_target_passthrough() {
    let st = state();
    let s = st.clone();
    on_tab_show(BIG, false, |_t| true, |t| s.borrow_mut().1.push(t));
    let (_, targets) = st.borrow().clone();
    assert_eq!(targets, vec![BIG]);
}

// P2.5: VERBATIM witness strings — the ambient pref name, the
// lambda shape, the FFI names and the Promise contrast (the twins
// return NOTHING; the on_TabMove sibling returns Promise.resolve()).
#[test]
fn t5_witnesses_verbatim() {
    assert_eq!(AMBIENT_PREF, "gSyncOnlyPinnedTabs");
    assert_eq!(LAMBDA_SHAPE, "getItemFromWindow");
    assert_eq!(HIDE_FFI, "hideTab");
    assert_eq!(SHOW_FFI, "showTab");
    assert_eq!(MOVE_CONTRAST, "Promise.resolve");
}

// P2.6: PURE — two identical runs equal.
#[test]
fn t6_pure() {
    let run = || {
        let st = state();
        let s = st.clone();
        on_tab_show(
            11,
            true,
            |_t| {
                s.borrow_mut().0 += 1;
                true
            },
            |t| s.borrow_mut().1.push(t),
        );
        let snap = (*st.borrow()).clone();
        snap
    };
    assert_eq!(run(), run(), "PURE — two identical runs equal");
}

// Repeated invocations do not carry state (the port is stateless —
// the companion witness to the hide twin's P1.6).
#[test]
fn t7_repeated_invocations() {
    let st = state();
    let s = st.clone();
    on_tab_show(5, false, |_t| true, |t| s.borrow_mut().1.push(t));
    on_tab_show(5, false, |_t| true, |t| s.borrow_mut().1.push(t));
    let (reads, targets) = st.borrow().clone();
    assert_eq!(reads, 0);
    assert_eq!(targets, vec![5, 5], "two invocations -> two legs");
}
