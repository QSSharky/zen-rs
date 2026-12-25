// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: the leading-edge throttle factory —
// `src/zen/mods/ZenMods.mjs:383` (Q2017 — size 12): `let timerFlag =
// null;` + the returned closure `(...args) => { if (timerFlag ===
// null) { mainFunction(...args); timerFlag = setTimeout(() => {
// timerFlag = null; }, delay); } }`. The rig REPLACES the host timer
// machinery: the arm_timeout seam records (delay, callback) and hands
// out fresh u64 handles; the HOST fires the recorded reset callbacks
// manually (async host-timer semantics — the port owns the sync legs
// only). Citations: ZenMods.mjs:383 — the queue row Q2017 (own line,
// exact, no range). Pins from probe b206_probe.js P1 (Node v24
// host-language reimplementation; NOT original-code runs).
// Complexity 12 <= 20 — the floor-7 test set (the GOAL §3 rule) +
// per-leg witnesses. The DEAD-API note (zero call sites in the whole
// original src/) rides the timers.rs module doc.
use rewritten_rust::zen::mods::timers::throttle;
use std::cell::RefCell;
use std::rc::Rc;

/// The rig: main-call log + arm log (delay per arm) + recorded reset
/// callbacks + issued handles. The handles start at 100 (JS ids start
/// at 1 — the offset is irrelevant to the port; the u64 handle is
/// opaque, the B202/B205 identity precedent).
struct Rig {
    calls: Rc<RefCell<Vec<u64>>>,
    delays: Rc<RefCell<Vec<u64>>>,
    callbacks: Rc<RefCell<Vec<Box<dyn FnMut()>>>>,
    handles: Rc<RefCell<Vec<u64>>>,
    next: Rc<RefCell<u64>>,
}

impl Rig {
    fn new() -> Rig {
        Rig {
            calls: Rc::new(RefCell::new(Vec::new())),
            delays: Rc::new(RefCell::new(Vec::new())),
            callbacks: Rc::new(RefCell::new(Vec::new())),
            handles: Rc::new(RefCell::new(Vec::new())),
            next: Rc::new(RefCell::new(100)),
        }
    }

    /// Build the closure under test with delay 250 (a VERBATIM
    /// passthrough witness value — the port owns no constant).
    fn throttle_fn(&self) -> Box<dyn FnMut(u64)> {
        let calls = Rc::clone(&self.calls);
        let delays = Rc::clone(&self.delays);
        let callbacks = Rc::clone(&self.callbacks);
        let handles = Rc::clone(&self.handles);
        let next = Rc::clone(&self.next);
        throttle(
            move |handle| calls.borrow_mut().push(handle),
            250,
            move |delay_arg: u64, cb: Box<dyn FnMut()>| -> u64 {
                delays.borrow_mut().push(delay_arg);
                callbacks.borrow_mut().push(cb);
                let id = *next.borrow();
                *next.borrow_mut() += 1;
                handles.borrow_mut().push(id);
                id
            },
        )
    }

    /// Fire the recorded callback at `index` (the host timer elapses).
    fn fire(&self, index: usize) {
        assert!(
            index < self.callbacks.borrow().len(),
            "fire: the recorded callback index exists"
        );
        let mut cb = self.callbacks.borrow_mut().remove(index);
        cb();
    }

    fn call_count(&self) -> usize {
        self.calls.borrow().len()
    }
    fn arm_count(&self) -> usize {
        self.delays.borrow().len()
    }
}

/// T1: the leading edge — the FIRST call executes main immediately
/// (probe P1.1) and arms exactly once with the VERBATIM delay (P1.2 +
/// P1.3); the returned handle is the per-call argument identity.
#[test]
fn leading_edge_executes_and_arms_once() {
    let rig = Rig::new();
    let mut f = rig.throttle_fn();
    f(7);
    assert_eq!(*rig.calls.borrow(), vec![7], "T1: main ran with the handle");
    assert_eq!(*rig.delays.borrow(), vec![250], "T1: delay VERBATIM");
    assert_eq!(rig.arm_count(), 1, "T1: one arm only");
    assert_eq!(*rig.handles.borrow(), vec![100], "T1: fresh handle issued");
}

/// T2: the armed window — calls while armed are NO-OPs: main is NOT
/// re-executed (P1.4) and NO re-arm happens (P1.5). The null-guard is
/// the whole throttle semantics.
#[test]
fn ignored_within_armed_window() {
    let rig = Rig::new();
    let mut f = rig.throttle_fn();
    f(1);
    f(2);
    f(3);
    assert_eq!(
        *rig.calls.borrow(),
        vec![1],
        "T2: only the leading call ran"
    );
    assert_eq!(rig.arm_count(), 1, "T2: no re-arm while armed");
}

/// T3: after the reset callback fires (the host timer elapsed — the
/// slot nulls), the NEXT call executes again (P1.7) and re-arms with a
/// FRESH handle (P1.10).
#[test]
fn reset_reopens_the_window() {
    let rig = Rig::new();
    let mut f = rig.throttle_fn();
    f(1);
    rig.fire(0); // the reset leg — timerFlag = null
    f(2);
    assert_eq!(*rig.calls.borrow(), vec![1, 2], "T3: post-reset call ran");
    assert_eq!(rig.arm_count(), 2, "T3: re-armed");
    assert_eq!(*rig.handles.borrow(), vec![100, 101], "T3: fresh handle");
}

/// T4: the handle forwarding — every leading call passes ITS handle
/// verbatim into main (the (...args) rest-args forwarding rides
/// host-side — the B333 precedent; the port closure is per-call).
#[test]
fn handles_forwarded_verbatim() {
    let rig = Rig::new();
    let mut f = rig.throttle_fn();
    f(11);
    rig.fire(0); // the fire REMOVES — the next callback re-takes index 0
    f(22);
    rig.fire(0);
    f(33);
    assert_eq!(*rig.calls.borrow(), vec![11, 22, 33], "T4: verbatim");
}

/// T5: the reset callback NEVER calls main — it only nulls the slot
/// (P1.6: the JS body `() => { timerFlag = null; }` has no main leg).
#[test]
fn reset_callback_never_calls_main() {
    let rig = Rig::new();
    let mut f = rig.throttle_fn();
    f(1);
    rig.fire(0);
    assert_eq!(rig.call_count(), 1, "T5: the reset ran main-free");
}

/// T6: multi-cycle — arm / fire / call loops keep the state machine
/// consistent (P1.12): three full cycles (leading call, reset fires,
/// next leading call) — one main + one arm + one fresh handle each.
#[test]
fn multi_cycle_loop() {
    let rig = Rig::new();
    let mut f = rig.throttle_fn();
    f(1);
    rig.fire(0); // fire REMOVES — chronological order = index 0 always
    f(2);
    rig.fire(0);
    f(3);
    assert_eq!(*rig.calls.borrow(), vec![1, 2, 3], "T6: one main per cycle");
    assert_eq!(rig.arm_count(), 3, "T6: one arm per cycle");
    assert_eq!(
        *rig.handles.borrow(),
        vec![100, 101, 102],
        "T6: fresh handles"
    );
}

/// T7: the delay passthrough is stable across cycles — every arm
/// receives the SAME verbatim delay (the port owns no constant; the
/// delay rides the factory parameter).
#[test]
fn delay_passthrough_stable() {
    let rig = Rig::new();
    let mut f = rig.throttle_fn();
    f(1);
    rig.fire(0);
    f(2);
    assert_eq!(*rig.delays.borrow(), vec![250, 250], "T7: stable delay");
}

/// T8: the structural witness — the port signature carries NO
/// clear-timeout seam (throttle NEVER clears — probe P1.11): the
/// type system is the proof; this test pins the behavioural
/// consequence — the stored id is only ever read through the
/// None-check (the re-arm issues a NEW handle, the old one is never
/// referenced again — the handles log shows monotonic issuance).
#[test]
fn no_clear_leg_structural() {
    let rig = Rig::new();
    let mut f = rig.throttle_fn();
    f(1);
    let first = rig.handles.borrow()[0];
    rig.fire(0);
    f(2);
    let handles = rig.handles.borrow();
    assert!(
        handles.iter().all(|h| *h >= first) && handles.len() == 2,
        "T8: monotonic fresh handles — no reuse, no clear"
    );
}
