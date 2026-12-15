// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::Cell;
use std::cell::RefCell;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::rc::Rc;

// Clean-room port of `restartToUpdate` (Q0414). Original
// `src/zen/about/zen-about.js:229-259`: state guard (!= STATE_PENDING ->
// return); #show("restarting", textId :234); cancelQuit PRBool carrier +
// notifyObservers("quit-application-requested", "restart") :236-243;
// .data set -> onUpdateStatus(READY_FOR_RESTART) :244-247; inSafeMode ->
// restartInSafeMode(eAttemptQuit) :248-251; !startup.quit(eAttemptQuit |
// eRestart) -> onUpdateStatus(READY_FOR_RESTART) :252-258. Consumer: :323
// (READY_FOR_RESTART action, family onUpdateStatus Q0415 — unported, seam).
// The port owns the control flow + every literal (section/textId/contract/
// topic/reason + the bitwise OR of the quit flags); FFI reads are host-side
// values (house style B071/B074).
use rewritten_rust::zen::about::restart_to_update;

const READY_STATUS: u32 = 7;

struct Wiring {
    log: Rc<RefCell<Vec<String>>>,
    show_calls: Rc<Cell<usize>>,
    notify_calls: Rc<Cell<usize>>,
    safe_calls: Rc<Cell<usize>>,
    quit_calls: Rc<Cell<usize>>,
    status_calls: Rc<Cell<usize>>,
    notify_args: Rc<RefCell<Vec<String>>>,
    flags: Rc<RefCell<Vec<u32>>>,
}

fn wiring() -> Wiring {
    Wiring {
        log: Rc::new(RefCell::new(Vec::<String>::new())),
        show_calls: Rc::new(Cell::new(0)),
        notify_calls: Rc::new(Cell::new(0)),
        safe_calls: Rc::new(Cell::new(0)),
        quit_calls: Rc::new(Cell::new(0)),
        status_calls: Rc::new(Cell::new(0)),
        notify_args: Rc::new(RefCell::new(Vec::<String>::new())),
        flags: Rc::new(RefCell::new(Vec::<u32>::new())),
    }
}

fn run(
    state: u32,
    pending: u32,
    cancel_data: bool,
    in_safe: bool,
    quit_result: bool,
    e_attempt_quit: u32,
    e_restart: u32,
) -> Wiring {
    let w = wiring();
    // Every seam clones the shared recorders; bools are Copy, so the move
    // captures are conflict-free (B069/B070 lessons).
    let (log, show_calls, notify_calls, safe_calls, quit_calls, status_calls) = (
        w.log.clone(),
        w.show_calls.clone(),
        w.notify_calls.clone(),
        w.safe_calls.clone(),
        w.quit_calls.clone(),
        w.status_calls.clone(),
    );
    let notify_args = w.notify_args.clone();
    let flags = w.flags.clone();
    // Per-closure clones: Rc is not Copy, each move closure needs its own
    // handle (B069/B070 lessons).
    let show_log = log.clone();
    let notify_log = log.clone();
    let safe_log = log.clone();
    let quit_log = log.clone();
    let status_log = log.clone();
    let safe_flags = flags.clone();
    let quit_flags = flags.clone();
    restart_to_update(
        state,
        pending,
        move |section: &str, text_id: &str| {
            show_calls.set(show_calls.get() + 1);
            show_log
                .borrow_mut()
                .push(format!("show:{section}:{text_id}"));
        },
        move |contract: &str, topic: &str, reason: &str| {
            notify_calls.set(notify_calls.get() + 1);
            notify_args.borrow_mut().push(contract.to_string());
            notify_args.borrow_mut().push(topic.to_string());
            notify_args.borrow_mut().push(reason.to_string());
            notify_log.borrow_mut().push("notify".to_string());
            cancel_data
        },
        in_safe,
        e_attempt_quit,
        e_restart,
        move |flag: u32| {
            safe_calls.set(safe_calls.get() + 1);
            safe_flags.borrow_mut().push(flag);
            safe_log.borrow_mut().push("safe".to_string());
        },
        move |flag: u32| {
            quit_calls.set(quit_calls.get() + 1);
            quit_flags.borrow_mut().push(flag);
            quit_log.borrow_mut().push("quit".to_string());
            quit_result
        },
        READY_STATUS,
        move |status: u32| {
            status_calls.set(status_calls.get() + 1);
            status_log.borrow_mut().push(format!("status:{status}"));
        },
    );
    w
}

fn reference_log(
    state: u32,
    pending: u32,
    cancel_data: bool,
    in_safe: bool,
    quit_result: bool,
) -> Vec<String> {
    // Independent reference mirroring :231-258: the guard, the show row,
    // the notify + .data branch, the safe-mode branch, the quit branch.
    let mut log = Vec::new();
    if state != pending {
        return log;
    }
    log.push("show:restarting:zen-about-update-restarting".to_string());
    log.push("notify".to_string());
    if cancel_data {
        log.push(format!("status:{READY_STATUS}"));
        return log;
    }
    if in_safe {
        log.push("safe".to_string());
        return log;
    }
    log.push("quit".to_string());
    if !quit_result {
        log.push(format!("status:{READY_STATUS}"));
    }
    log
}

#[test]
fn unit_guard_not_pending_early_return() {
    // :231-233: any state except STATE_PENDING returns BEFORE the show row —
    // no seam fires at all.
    let pending = 2u32;
    for state in [0u32, 1, 3, 4, u32::MAX, pending - 1, pending + 1] {
        if state == pending {
            continue;
        }
        let w = run(state, pending, true, true, true, 1, 256);
        assert_eq!(*w.log.borrow(), Vec::<String>::new(), "state {state}");
        assert_eq!(w.show_calls.get(), 0);
        assert_eq!(w.notify_calls.get(), 0);
        assert_eq!(w.safe_calls.get(), 0);
        assert_eq!(w.quit_calls.get(), 0);
        assert_eq!(w.status_calls.get(), 0);
    }
}

#[test]
fn unit_happy_path_pending_quit_succeeds() {
    // Pending + no .data + not safe + quit succeeded: the full sequence
    // show -> notify -> quit, and NO status call (quit succeeded).
    let w = run(2, 2, false, false, true, 1, 256);
    assert_eq!(
        *w.log.borrow(),
        vec![
            "show:restarting:zen-about-update-restarting".to_string(),
            "notify".to_string(),
            "quit".to_string(),
        ]
    );
    assert_eq!(w.show_calls.get(), 1);
    assert_eq!(w.notify_calls.get(), 1);
    assert_eq!(w.safe_calls.get(), 0);
    assert_eq!(w.quit_calls.get(), 1);
    assert_eq!(w.status_calls.get(), 0);
}

#[test]
fn contract_pinned_literals_and_flag_or() {
    // Pinned: the show section/textId literals verbatim (:234); the three
    // notify literals verbatim (:236-242 contract id, topic, reason); the
    // quit flags are OR-ed, NOT summed (:254: 1 | 3 = 3, not 4); the order
    // show -> notify -> quit.
    let w = run(5, 5, false, false, true, 1, 3);
    assert_eq!(
        *w.notify_args.borrow(),
        vec![
            "@mozilla.org/supports-PRBool;1".to_string(),
            "quit-application-requested".to_string(),
            "restart".to_string(),
        ]
    );
    assert_eq!(*w.flags.borrow(), vec![1 | 3]);
    assert_eq!(w.flags.borrow()[0], 3);
    let log_borrow = w.log.borrow();
    let order: Vec<&str> = log_borrow.iter().map(|s| s.as_str()).collect();
    assert_eq!(
        order,
        vec![
            "show:restarting:zen-about-update-restarting",
            "notify",
            "quit"
        ]
    );
}

#[test]
fn edge_case_domain_vs_reference() {
    // Domain: states around the boundary x cancel data x safe mode x quit
    // result vs the independent reference; branch invariants: cancel -> no
    // safe/quit; safe -> no quit; guard fail -> nothing.
    let pending = 2u32;
    let states = [0u32, 1, 2, 3, 4, u32::MAX];
    for state in states {
        for cancel_data in [false, true] {
            for in_safe in [false, true] {
                for quit_result in [false, true] {
                    let w = run(state, pending, cancel_data, in_safe, quit_result, 1, 256);
                    let expected = reference_log(state, pending, cancel_data, in_safe, quit_result);
                    assert_eq!(
                        *w.log.borrow(),
                        expected,
                        "state={state} cancel={cancel_data} safe={in_safe} quit={quit_result}"
                    );
                    if state != pending {
                        continue;
                    }
                    if cancel_data {
                        assert_eq!(w.safe_calls.get(), 0);
                        assert_eq!(w.quit_calls.get(), 0);
                        assert_eq!(w.status_calls.get(), 1);
                    } else if in_safe {
                        assert_eq!(w.safe_calls.get(), 1);
                        assert_eq!(w.quit_calls.get(), 0);
                        assert_eq!(w.status_calls.get(), 0);
                    } else {
                        assert_eq!(w.quit_calls.get(), 1);
                        assert_eq!(w.status_calls.get(), usize::from(!quit_result));
                    }
                }
            }
        }
    }
}

#[test]
fn no_state_deterministic() {
    // The method keeps no state: 50 independent runs with the same inputs
    // give the same sequence; every branch fires its seams exactly once.
    for _ in 0..50 {
        let w = run(2, 2, false, false, false, 1, 256);
        assert_eq!(
            *w.log.borrow(),
            vec![
                "show:restarting:zen-about-update-restarting".to_string(),
                "notify".to_string(),
                "quit".to_string(),
                format!("status:{READY_STATUS}"),
            ]
        );
        assert_eq!(w.show_calls.get(), 1);
        assert_eq!(w.notify_calls.get(), 1);
        assert_eq!(w.quit_calls.get(), 1);
        assert_eq!(w.status_calls.get(), 1);
    }
}

#[test]
fn behavioral_consumers_family_witness() {
    // Consumer :323: the READY_FOR_RESTART action calls restartToUpdate;
    // the method itself reports READY_FOR_RESTART back through the
    // onUpdateStatus seam (family B070 show: the "ready" row with the
    // restart button). Witness: cancel_data path -> status seam receives
    // the ready status exactly once.
    let w = run(2, 2, true, false, true, 1, 256);
    assert_eq!(w.status_calls.get(), 1);
    assert_eq!(
        *w.log.borrow(),
        vec![
            "show:restarting:zen-about-update-restarting".to_string(),
            "notify".to_string(),
            format!("status:{READY_STATUS}"),
        ]
    );
    // The quit-failure path reports the SAME status value (:257).
    let w2 = run(2, 2, false, false, false, 1, 256);
    assert_eq!(w2.status_calls.get(), 1);
    assert!(w2
        .log
        .borrow()
        .last()
        .is_some_and(|entry| entry == &format!("status:{READY_STATUS}")));
}

#[test]
fn adversarial_panics_and_extreme_values() {
    // Extreme-but-valid values pass through: MAX state equal to pending
    // proceeds; zero flags OR to zero. A PANICKING seam propagates on every
    // branch — the original has no try/catch (:229-259).
    let w = run(u32::MAX, u32::MAX, false, false, true, 0, 0);
    assert_eq!(w.quit_calls.get(), 1);
    assert_eq!(*w.flags.borrow(), vec![0]);
    let throwing_show = |_: &str, _: &str| panic!("show threw");
    let caught = catch_unwind(AssertUnwindSafe(move || {
        restart_to_update(
            2,
            2,
            throwing_show,
            |_, _, _| false,
            false,
            1,
            256,
            |_| {},
            |_| true,
            READY_STATUS,
            |_| {},
        )
    }));
    assert!(caught.is_err());
    let throwing_notify = |_: &str, _: &str, _: &str| -> bool {
        panic!("notifyObservers threw");
    };
    let caught2 = catch_unwind(AssertUnwindSafe(move || {
        restart_to_update(
            2,
            2,
            |_, _| {},
            throwing_notify,
            false,
            1,
            256,
            |_| {},
            |_| true,
            READY_STATUS,
            |_| {},
        )
    }));
    assert!(caught2.is_err());
    let throwing_quit = |_: u32| -> bool {
        panic!("startup.quit threw");
    };
    let caught3 = catch_unwind(AssertUnwindSafe(move || {
        restart_to_update(
            2,
            2,
            |_, _| {},
            |_, _, _| false,
            false,
            1,
            256,
            |_| {},
            throwing_quit,
            READY_STATUS,
            |_| {},
        )
    }));
    assert!(caught3.is_err());
    let throwing_status = |_: u32| panic!("onUpdateStatus threw");
    let caught4 = catch_unwind(AssertUnwindSafe(move || {
        restart_to_update(
            2,
            2,
            |_, _| {},
            |_, _, _| true,
            false,
            1,
            256,
            |_| {},
            |_| true,
            READY_STATUS,
            throwing_status,
        )
    }));
    assert!(caught4.is_err());
}

// ---------------------------------------------------------------------------
// RETRO (P4, GOAL §3 step 3): per-branch unit tests — one `branch_<case>` per
// control-flow branch of `restart_to_update` (:231-258): the state guard, the
// cancel-quit (.data set) branch, the safe-mode branch, and the quit
// failed/succeeded outcomes.
// ---------------------------------------------------------------------------

#[test]
fn branch_state_guard_early_return() {
    // state != pending -> nothing fires (:231-233).
    let w = run(1, 2, false, false, false, 256, 512);
    assert!(w.log.borrow().is_empty(), "guard returns before any seam");
    assert_eq!(w.show_calls.get(), 0);
    assert_eq!(w.notify_calls.get(), 0);
    assert_eq!(w.safe_calls.get(), 0);
    assert_eq!(w.quit_calls.get(), 0);
    assert_eq!(w.status_calls.get(), 0);
}

#[test]
fn branch_cancel_quit_sets_ready() {
    // notify_quit_requested set .data -> READY_FOR_RESTART and stop (:236-247).
    let w = run(2, 2, true, false, true, 256, 512);
    assert_eq!(
        *w.log.borrow(),
        vec![
            "show:restarting:zen-about-update-restarting".to_string(),
            "notify".to_string(),
            format!("status:{READY_STATUS}"),
        ]
    );
    assert_eq!(w.show_calls.get(), 1);
    assert_eq!(w.notify_calls.get(), 1);
    assert_eq!(w.status_calls.get(), 1);
    assert_eq!(w.safe_calls.get(), 0, "safe mode not reached");
    assert_eq!(w.quit_calls.get(), 0, "quit not reached");
}

#[test]
fn branch_safe_mode_restart() {
    // No .data, in safe mode -> restart in safe mode and stop (:248-251).
    let w = run(2, 2, false, true, true, 256, 512);
    assert_eq!(
        *w.log.borrow(),
        vec![
            "show:restarting:zen-about-update-restarting".to_string(),
            "notify".to_string(),
            "safe".to_string(),
        ]
    );
    assert_eq!(w.safe_calls.get(), 1);
    assert_eq!(w.quit_calls.get(), 0, "quit not reached");
    assert_eq!(w.status_calls.get(), 0);
}

#[test]
fn branch_quit_failed_sets_ready() {
    // Startup quit failed -> READY_FOR_RESTART (:252-258).
    let w = run(2, 2, false, false, false, 256, 512);
    assert_eq!(
        *w.log.borrow(),
        vec![
            "show:restarting:zen-about-update-restarting".to_string(),
            "notify".to_string(),
            "quit".to_string(),
            format!("status:{READY_STATUS}"),
        ]
    );
    assert_eq!(w.quit_calls.get(), 1);
    assert_eq!(w.status_calls.get(), 1);
    assert_eq!(w.safe_calls.get(), 0);
}

#[test]
fn branch_quit_succeeded_no_status() {
    // Startup quit succeeded -> no status change.
    let w = run(2, 2, false, false, true, 256, 512);
    assert_eq!(
        *w.log.borrow(),
        vec![
            "show:restarting:zen-about-update-restarting".to_string(),
            "notify".to_string(),
            "quit".to_string(),
        ]
    );
    assert_eq!(w.quit_calls.get(), 1);
    assert_eq!(w.status_calls.get(), 0, "quit succeeded: no status");
    assert_eq!(w.safe_calls.get(), 0);
}
