// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Integration-phase LAYER 2 tests — adapter family 1: the
// deterministic virtual clock (src/host/clock.rs). The clock fills
// the timer legs of the ports (the clear_timeout-style functional
// seams — e.g. clean_box_animation_state, download_animation.rs:121)
// for the layer-4 harness feed: no wall time, no threads, JS
// setTimeout ordering semantics.
//
// NOTE: the single-pass leg of `advance` (a callback scheduled by a
// running callback is NOT due in the same advance) — the scheduler
// handle NOW EXISTS (VirtualClock::handle — INTEGRATION-8): the
// scheduled closures capture it and reschedule/cancel from inside
// (the JS setTimeout-self pattern); the handle tests below cover
// the rule end-to-end (the due-set-collected-before-first-run doc
// contract is the observable).

use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::host::clock::VirtualClock;
use rewritten_rust::host::clock_handle::ClockHandle;

#[test]
fn fresh_clock_starts_at_zero_empty() {
    let clock = VirtualClock::new();
    assert_eq!(clock.now(), 0);
    assert_eq!(clock.pending_len(), 0);
}

#[test]
fn schedule_ids_are_monotonic_from_zero() {
    let mut clock = VirtualClock::new();
    let a = clock.schedule(10, || {});
    let b = clock.schedule(5, || {});
    let c = clock.schedule(0, || {});
    assert_eq!((a, b, c), (0, 1, 2));
    assert_eq!(clock.pending_len(), 3);
}

#[test]
fn delay_boundary_fires_exactly_at_now_plus_delay() {
    let mut clock = VirtualClock::new();
    let ran = Rc::new(Cell::new(false));
    let r = Rc::clone(&ran);
    clock.schedule(100, move || r.set(true));
    assert_eq!(clock.advance(99), 0, "one tick early: nothing runs");
    assert!(!ran.get());
    assert_eq!(clock.advance(1), 1, "the boundary tick runs it");
    assert!(ran.get());
    assert_eq!(clock.pending_len(), 0, "fired callbacks leave pending");
}

#[test]
fn cancel_prevents_firing_and_unknown_id_is_a_noop() {
    let mut clock = VirtualClock::new();
    let ran = Rc::new(Cell::new(false));
    let r = Rc::clone(&ran);
    let id = clock.schedule(10, move || r.set(true));
    clock.cancel(999); // unknown id — the clearTimeout-on-unknown leg
    clock.cancel(id);
    assert_eq!(clock.pending_len(), 0);
    assert_eq!(clock.advance(100), 0);
    assert!(!ran.get());
}

#[test]
fn cancel_after_fire_is_a_noop() {
    let mut clock = VirtualClock::new();
    let id = clock.schedule(5, || {});
    assert_eq!(clock.advance(5), 1);
    clock.cancel(id); // already fired — no panic, no double-run
    assert_eq!(clock.pending_len(), 0);
    assert_eq!(clock.advance(100), 0);
}

#[test]
fn equal_delays_fire_in_insertion_order() {
    let mut clock = VirtualClock::new();
    let order = Rc::new(RefCell::new(Vec::new()));
    for tag in ["a", "b", "c"] {
        let o = Rc::clone(&order);
        clock.schedule(7, move || o.borrow_mut().push(tag));
    }
    assert_eq!(clock.advance(7), 3);
    let seen = order.borrow().clone();
    assert_eq!(seen, vec!["a", "b", "c"], "insertion order among equals");
}

#[test]
fn earlier_fire_times_run_first_regardless_of_insertion() {
    let mut clock = VirtualClock::new();
    let order = Rc::new(RefCell::new(Vec::new()));
    let o = Rc::clone(&order);
    clock.schedule(100, move || o.borrow_mut().push("late"));
    let o = Rc::clone(&order);
    clock.schedule(10, move || o.borrow_mut().push("early"));
    assert_eq!(clock.advance(100), 2);
    let seen = order.borrow().clone();
    assert_eq!(seen, vec!["early", "late"]);
}

#[test]
fn partial_advance_leaves_later_callbacks_pending() {
    let mut clock = VirtualClock::new();
    let ran = Rc::new(Cell::new(0u32));
    for _ in 0..3 {
        let r = Rc::clone(&ran);
        clock.schedule(10, move || r.set(r.get() + 1));
    }
    assert_eq!(clock.advance(5), 0, "too early: nothing is due");
    assert_eq!(ran.get(), 0);
    assert_eq!(clock.pending_len(), 3);
    assert_eq!(clock.advance(5), 3, "now=10: all three fire");
    assert_eq!(ran.get(), 3);
    assert_eq!(clock.pending_len(), 0);
}

#[test]
fn canceled_ids_are_never_reused() {
    let mut clock = VirtualClock::new();
    let a = clock.schedule(1, || {});
    let b = clock.schedule(1, || {});
    clock.cancel(a);
    clock.advance(1); // b fires; a is gone
    let c = clock.schedule(1, || {});
    assert_ne!(c, a, "the id domain is monotonic — no reuse");
    assert_eq!(c, 2);
    assert_eq!(b, 1);
}

#[test]
fn big_advance_runs_everything_in_fire_order() {
    let mut clock = VirtualClock::new();
    let order = Rc::new(RefCell::new(Vec::new()));
    for (delay, tag) in [(5u64, "e5"), (1, "e1"), (3, "e3")] {
        let o = Rc::clone(&order);
        clock.schedule(delay, move || o.borrow_mut().push(tag));
    }
    assert_eq!(clock.advance(1000), 3);
    let seen = order.borrow().clone();
    assert_eq!(seen, vec!["e1", "e3", "e5"], "fire_at order wins");
}

#[test]
fn clear_timeout_disarm_pattern_leaves_no_pending() {
    // The download_animation.rs:121 pattern: state holds the pending
    // id; disarm cancels it; advance runs nothing.
    let mut clock = VirtualClock::new();
    let mut timeout_id: Option<u64> = None;
    let ran = Rc::new(Cell::new(false));
    let r = Rc::clone(&ran);
    timeout_id = Some(clock.schedule(300, move || r.set(true)));
    // Disarm (the clean_box_animation_state leg):
    if let Some(id) = timeout_id.take() {
        clock.cancel(id);
    }
    assert_eq!(clock.pending_len(), 0);
    assert_eq!(clock.advance(1000), 0);
    assert!(!ran.get());
}

#[test]
fn advance_returns_the_ran_count_across_mixed_delays() {
    let mut clock = VirtualClock::new();
    for delay in [0u64, 1, 2, 10, 20] {
        clock.schedule(delay, || {});
    }
    assert_eq!(clock.advance(1), 2, "delays 0 and 1 due");
    assert_eq!(clock.pending_len(), 3);
    assert_eq!(clock.advance(9), 2, "delays 2 and 10 due at now=10");
    assert_eq!(clock.pending_len(), 1);
    assert_eq!(clock.advance(10), 1, "delay 20 due at now=20");
    assert_eq!(clock.pending_len(), 0);
    assert_eq!(clock.advance(100), 0);
}

// --- INTEGRATION-8: the self-reschedule handle ------------------------------

/// The chain-step helper (the layer-4 time-ordered scenario shape):
/// step `n` runs, pushes its number, and schedules step `n+1`
/// through the handle (delay 10 each — the JS setTimeout-self
/// pattern).
fn chain_step(handle: &ClockHandle, log: &Rc<RefCell<Vec<u32>>>, step: u32, last: u32) {
    if step > last {
        return;
    }
    let h = handle.clone();
    let l = Rc::clone(log);
    handle.schedule(10, move || {
        l.borrow_mut().push(step);
        if step < last {
            chain_step(&h, &l, step + 1, last);
        }
    });
}

#[test]
fn handle_self_reschedule_chain() {
    // The JS setTimeout-self pattern: step1's callback schedules
    // step2 through the handle; the single-pass leg — step2 is NOT
    // due in the same advance; the NEXT advance runs it. (The
    // re-entrancy: the nested borrow_mut through the handle does
    // NOT panic — the bind-first guard in advance.)
    let mut clock = VirtualClock::new();
    let handle = clock.handle();
    let log = Rc::new(RefCell::new(Vec::<&str>::new()));
    {
        let log1 = Rc::clone(&log);
        let h2 = handle.clone();
        let l2 = Rc::clone(&log);
        clock.schedule(10, move || {
            log1.borrow_mut().push("step1");
            h2.schedule(10, move || l2.borrow_mut().push("step2"));
        });
    }
    assert_eq!(clock.advance(10), 1, "step1 runs");
    assert_eq!(
        *log.borrow(),
        vec!["step1"],
        "the reschedule is NOT due in the same pass"
    );
    assert_eq!(clock.pending_len(), 1, "the step2 leg is pending");
    assert_eq!(clock.advance(10), 1, "step2 runs on the NEXT advance");
    assert_eq!(
        *log.borrow(),
        vec!["step1", "step2"],
        "the time-ordered chain"
    );
}

#[test]
fn handle_delay_zero_not_due_same_pass() {
    // The delay-0 reschedule: lands at the CURRENT now (fire_at ==
    // target) but the due set was collected BEFORE the first run —
    // it runs on the NEXT advance (the single-pass semantics —
    // now genuinely observable through the handle).
    let mut clock = VirtualClock::new();
    let handle = clock.handle();
    let counter = Rc::new(Cell::new(0usize));
    {
        let c1 = Rc::clone(&counter);
        let h = handle.clone();
        clock.schedule(5, move || {
            c1.set(c1.get() + 1);
            h.schedule(0, move || c1.set(c1.get() + 1));
        });
    }
    assert_eq!(clock.advance(5), 1);
    assert_eq!(
        counter.get(),
        1,
        "the delay-0 reschedule did NOT run in the same pass"
    );
    assert_eq!(clock.pending_len(), 1);
    assert_eq!(clock.advance(0), 1, "the next advance (dt=0) runs it");
    assert_eq!(counter.get(), 2);
}

#[test]
fn handle_cancel_sibling() {
    // The cancel leg through the handle: a callback cancels its
    // sibling timer (the disarm pattern — the clear_timeout domain;
    // the sibling never fires).
    let mut clock = VirtualClock::new();
    let handle = clock.handle();
    let sibling_ran = Rc::new(Cell::new(false));
    {
        let sr = Rc::clone(&sibling_ran);
        let sibling_id = clock.schedule(100, move || sr.set(true));
        let h = handle.clone();
        clock.schedule(10, move || h.cancel(sibling_id));
    }
    assert_eq!(clock.advance(10), 1, "the cancelling callback runs");
    assert_eq!(clock.advance(200), 0, "the sibling was CANCELLED");
    assert!(!sibling_ran.get());
}

#[test]
fn handle_now_tracks_the_clock() {
    // The handle's now mirrors the clock (the shared state).
    let mut clock = VirtualClock::new();
    let handle = clock.handle();
    assert_eq!(handle.now(), clock.now());
    clock.schedule(7, || {});
    assert_eq!(clock.advance(7), 1);
    assert_eq!(handle.now(), 7);
    assert_eq!(handle.now(), clock.now(), "the shared-state leg");
}

#[test]
fn handle_ids_continue_the_clock_counter() {
    // The id domain is SHARED: the handle-scheduled id continues
    // the clock counter (monotonic across both entries — the
    // clear_timeout argument domain); the pending lens mirror.
    let mut clock = VirtualClock::new();
    let a = clock.schedule(5, || {});
    let handle = clock.handle();
    let b = handle.schedule(5, || {});
    let c = clock.schedule(5, || {});
    assert_eq!((a, b, c), (0, 1, 2), "the shared monotonic id domain");
    assert_eq!(handle.pending_len(), clock.pending_len());
}

#[test]
fn handle_three_step_time_ordered_chain() {
    // The layer-4 time-ordered scenario shape: a THREE-step chain
    // (each callback reschedules the next through the handle)
    // across advances — the fire order (fire_at, insertion) is
    // preserved; the chain ENDS (no infinite leg).
    let mut clock = VirtualClock::new();
    let handle = clock.handle();
    let log = Rc::new(RefCell::new(Vec::<u32>::new()));
    chain_step(&handle, &log, 1, 3);
    assert_eq!(clock.advance(10), 1, "step 1");
    assert_eq!(clock.advance(10), 1, "step 2");
    assert_eq!(clock.advance(10), 1, "step 3");
    assert_eq!(*log.borrow(), vec![1, 2, 3], "the fire order");
    assert_eq!(clock.advance(100), 0, "the chain ended");
}
