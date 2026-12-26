// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B232 (2026-12-27): backs queue Q2146 on_TabHide —
// original src/zen/sessionstore/ZenWindowSync.sys.mjs:1504. Ground
// truth: probe b232_probe.js 13/13 (pins P1.1-P1.7). The symmetric
// twin (Q2147 on_TabShow) is covered by
// zen_window_sync_on_tab_show_tests.rs. Complexity 13 <= 20 — the
// floor-7 test set (the GOAL §3 rule); the 7 P1 pins fold 1:1.
// State: Rc<RefCell<(reads, targets)>> (b224-b231 lessons).
use rewritten_rust::zen::sessionstore::zen_window_sync_handlers::on_tab_hide;
use std::cell::RefCell;
use std::rc::Rc;

type State = Rc<RefCell<(u32, Vec<u64>)>>;

const BIG: u64 = 1099511627776; // 2^40 — u64-scale handle witness.

fn state() -> State {
    Rc::new(RefCell::new((0, Vec::new())))
}

// P1.1: flag=false -> the && SHORT-CIRCUITS: is_pinned NEVER runs
// (read-counter witness — the Q2133 pattern), the leg RUNS.
#[test]
fn t1_flag_off_short_circuit() {
    let st = state();
    let s = st.clone();
    on_tab_hide(
        42,
        false,
        |_t| {
            s.borrow_mut().0 += 1;
            true
        },
        |t| s.borrow_mut().1.push(t),
    );
    let (reads, targets) = st.borrow().clone();
    assert_eq!(reads, 0, "flag=false -> is_pinned NEVER runs");
    assert_eq!(targets, vec![42]);
}

// P1.2: flag=true + pinned=true -> the leg RUNS (read happened).
#[test]
fn t2_flag_on_pinned_runs() {
    let st = state();
    let s = st.clone();
    on_tab_hide(
        7,
        true,
        |_t| {
            s.borrow_mut().0 += 1;
            true
        },
        |t| s.borrow_mut().1.push(t),
    );
    let (reads, targets) = st.borrow().clone();
    assert_eq!(reads, 1);
    assert_eq!(targets, vec![7]);
}

// P1.3: flag=true + pinned=false -> SILENCE (the guard fires).
#[test]
fn t3_flag_on_unpinned_silence() {
    let st = state();
    let s = st.clone();
    on_tab_hide(
        7,
        true,
        |_t| {
            s.borrow_mut().0 += 1;
            false
        },
        |t| s.borrow_mut().1.push(t),
    );
    let (reads, targets) = st.borrow().clone();
    assert_eq!(reads, 1, "the pinned read DID happen");
    assert!(targets.is_empty(), "the leg stays silent");
}

// P1.4: the event target PASSES THROUGH to the leg (u64 handle).
#[test]
fn t4_target_passthrough() {
    let st = state();
    let s = st.clone();
    on_tab_hide(BIG, false, |_t| true, |t| s.borrow_mut().1.push(t));
    let (_, targets) = st.borrow().clone();
    assert_eq!(targets, vec![BIG]);
}

// P1.5: full path — flag=true + pinned=true + big handle.
#[test]
fn t5_full_path() {
    let st = state();
    let s = st.clone();
    on_tab_hide(
        BIG,
        true,
        |_t| {
            s.borrow_mut().0 += 1;
            true
        },
        |t| s.borrow_mut().1.push(t),
    );
    let (reads, targets) = st.borrow().clone();
    assert_eq!(reads, 1);
    assert_eq!(targets, vec![BIG]);
}

// P1.6: PURE — two identical runs equal; repeated invocations do
// not carry state (the port is stateless).
#[test]
fn t6_pure_repeated() {
    let run = || {
        let st = state();
        let s = st.clone();
        on_tab_hide(5, false, |_t| true, |t| s.borrow_mut().1.push(t));
        let snap = (*st.borrow()).clone();
        snap
    };
    assert_eq!(run(), run(), "PURE — two identical runs equal");
    let st = state();
    let s = st.clone();
    on_tab_hide(5, false, |_t| true, |t| s.borrow_mut().1.push(t));
    on_tab_hide(5, false, |_t| true, |t| s.borrow_mut().1.push(t));
    let (_, targets) = st.borrow().clone();
    assert_eq!(targets, vec![5, 5], "two invocations -> two legs");
}

// P1.7: HIDE/SHOW SYMMETRY — identical behavior on all four guard
// combinations (the twins differ ONLY inside the host lambda).
#[test]
fn t7_hide_show_symmetry() {
    use rewritten_rust::zen::sessionstore::zen_window_sync_handlers::on_tab_show;
    for flag in [false, true] {
        for pinned in [false, true] {
            let a = state();
            let sa = a.clone();
            on_tab_hide(
                9,
                flag,
                |_t| {
                    sa.borrow_mut().0 += 1;
                    pinned
                },
                |t| sa.borrow_mut().1.push(t),
            );
            let b = state();
            let sb = b.clone();
            on_tab_show(
                9,
                flag,
                |_t| {
                    sb.borrow_mut().0 += 1;
                    pinned
                },
                |t| sb.borrow_mut().1.push(t),
            );
            assert_eq!(
                a.borrow().clone(),
                b.borrow().clone(),
                "symmetry at (flag={flag}, pinned={pinned})"
            );
        }
    }
}
