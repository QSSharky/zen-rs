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
// running callback is NOT due in the same advance) needs a
// scheduler handle inside the callback — the layer-4 harness will
// expose one; here the rule is covered from the outside (the due
// set is collected before the first run — see the doc comment).

use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::host::clock::VirtualClock;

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
