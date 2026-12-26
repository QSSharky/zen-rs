// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B237 (2026-12-27): backs queue Q1358 scheduleIdleCleanup --
// original src/zen/library/ZenLibrary.mjs:476. Ground truth: probe
// b237_probe.js 25/25 (pins P2.1-P2.6). The sibling (Q1359
// cancelIdleCleanup) is covered by zen_library_cancel_idle_cleanup_
// tests.rs (t6 wires the REAL cancel port as the seam -- the pair
// contract). Complexity 17 <= 20 -- the floor-7 test set (the GOAL
// section 3 rule); the pins fold 1:1 plus t4/t5 (seam-contract
// propagation + host-failure passthrough). The timer callback body
// (:479-490) is HOST-SIDE (the B205 schedule_close precedent) --
// witnessed by the probe, NOT by these bins. State: Rc<RefCell> leg
// logs (bind-first for EVERY closure capture -- the E0597 lesson,
// b235/b236).
#![forbid(unsafe_code)]
use rewritten_rust::zen::library::{cancel_idle_cleanup, schedule_idle_cleanup};
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn state() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

// P2.1: the cancel seam runs FIRST (the :477 call precedes :478),
// receiving the input carrier state; then set_timeout with the
// VERBATIM delay.
#[test]
fn t1_cancel_seam_first() {
    let log = state();
    let out = schedule_idle_cleanup(
        Some(11),
        Some(22),
        {
            let l = log.clone();
            move |ct: Option<u64>, ic: Option<u64>| {
                l.borrow_mut().push(format!("cancel({:?},{:?})", ct, ic));
                (None, None)
            }
        },
        {
            let l = log.clone();
            move |d: u64| {
                l.borrow_mut().push(format!("set({})", d));
                Some(77)
            }
        },
    );
    assert_eq!(out, (Some(77), None), "t1 sync out");
    let snap = log.borrow();
    assert_eq!(
        *snap,
        vec![
            "cancel(Some(11),Some(22))".to_string(),
            "set(30000)".to_string()
        ],
        "t1 order+delay"
    );
}

// P2.2: the delay leg argument is the VERBATIM constant 30000
// (CLEANUP_DELAY_MS -- ZenLibrary.mjs:39/:491).
#[test]
fn t2_verbatim_delay() {
    let log = state();
    let _out = schedule_idle_cleanup(
        None,
        None,
        |_ct: Option<u64>, _ic: Option<u64>| (None, None),
        {
            let l = log.clone();
            move |d: u64| {
                l.borrow_mut().push(format!("{}", d));
                Some(1)
            }
        },
    );
    let snap = log.borrow();
    assert_eq!(*snap, vec!["30000".to_string()], "t2 delay verbatim");
}

// P2.3: the synchronous output -- cleanupTimer = the set_timeout
// handle, idleCleanup stays null (the cancel nulled it at :477).
#[test]
fn t3_sync_out_shape() {
    let out = schedule_idle_cleanup(
        Some(5),
        Some(6),
        |_ct: Option<u64>, _ic: Option<u64>| (None, None),
        |_d: u64| Some(88),
    );
    assert_eq!(out, (Some(88), None), "t3 (handle, null)");
}

// P2.4: the seam contract -- the cancel closure's OUTPUT propagates
// FAITHFULLY (the host-side cancel nulls the fields; the port does
// not second-guess the seam).
#[test]
fn t4_cancel_out_propagates() {
    let out = schedule_idle_cleanup(
        Some(5),
        Some(6),
        |_ct: Option<u64>, _ic: Option<u64>| (Some(5), Some(9)),
        |_d: u64| Some(77),
    );
    assert_eq!(out, (Some(77), Some(9)), "t4 faithful propagation");
}

// P2.5: host failure -- set_timeout returning None (a JS setTimeout
// NEVER returns null in browsers; the model passes it through as-is,
// the :478 assignment takes the seam result unchanged).
#[test]
fn t5_set_timeout_none_passthrough() {
    let out = schedule_idle_cleanup(
        None,
        None,
        |_ct: Option<u64>, _ic: Option<u64>| (None, None),
        |_d: u64| None,
    );
    assert_eq!(out, (None, None), "t5 passthrough");
}

// P2.6: the PAIR CONTRACT -- wiring the REAL cancel_idle_cleanup
// port as the seam: the full leg order clear(11) -> cancel(22) ->
// set(30000) (the :477 method call runs the :495-502 guarded pair).
#[test]
fn t6_pair_contract_integration() {
    let log = state();
    let out = schedule_idle_cleanup(
        Some(11),
        Some(22),
        {
            let l = log.clone();
            move |ct: Option<u64>, ic: Option<u64>| {
                let l2 = l.clone();
                let l3 = l.clone();
                cancel_idle_cleanup(
                    ct,
                    ic,
                    move |h: u64| l2.borrow_mut().push(format!("clear({})", h)),
                    move |h: u64| l3.borrow_mut().push(format!("cancel({})", h)),
                )
            }
        },
        {
            let l = log.clone();
            move |d: u64| {
                l.borrow_mut().push(format!("set({})", d));
                Some(77)
            }
        },
    );
    assert_eq!(out, (Some(77), None), "t6 out");
    let snap = log.borrow();
    assert_eq!(
        *snap,
        vec![
            "clear(11)".to_string(),
            "cancel(22)".to_string(),
            "set(30000)".to_string()
        ],
        "t6 full order"
    );
}

// P2.7: purity -- two independent calls give the same shape (no
// hidden state between calls).
#[test]
fn t7_purity() {
    let call = || {
        schedule_idle_cleanup(
            None,
            None,
            |_ct: Option<u64>, _ic: Option<u64>| (None, None),
            |_d: u64| Some(42),
        )
    };
    assert_eq!(call(), (Some(42), None), "t7 first");
    assert_eq!(call(), (Some(42), None), "t7 second");
}
