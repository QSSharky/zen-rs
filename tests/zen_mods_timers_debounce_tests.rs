// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: the trailing-edge debounce factory —
// `src/zen/mods/ZenMods.mjs:396` (Q2018 — size 10): `let timerFlag;`
// + the returned closure `(...args) => { clearTimeout(timerFlag);
// timerFlag = setTimeout(() => { mainFunction(...args); }, wait); }`.
// The rig REPLACES the host timer machinery: the clear_timeout seam
// logs the cancelled handle (the host-side cancel — the rig simply
// never fires the cancelled callback), the arm_timeout seam records
// (wait, callback) and hands out fresh u64 handles. Citations:
// ZenMods.mjs:396 — the queue row Q2018 (own line, exact, no range).
// Pins from probe b206_probe.js P2 (Node v24 host-language
// reimplementation; NOT original-code runs). Complexity 10 <= 20 —
// the floor-7 test set (the GOAL §3 rule) + per-leg witnesses.
// The real call site: zen-settings.js:664 `gZenMods.debounce(event
// => {...}, 500)` (a single DOM event — the (...args) forwarding
// rides the host-side u64 handle, the B333/B202 precedents).
use rewritten_rust::zen::mods::timers::debounce;
use std::cell::RefCell;
use std::rc::Rc;

/// The rig: main-call log + clear log + arm log (wait per arm) +
/// recorded callbacks + issued handles (start at 100).
struct Rig {
    calls: Rc<RefCell<Vec<u64>>>,
    clears: Rc<RefCell<Vec<u64>>>,
    waits: Rc<RefCell<Vec<u64>>>,
    callbacks: Rc<RefCell<Vec<Box<dyn FnMut()>>>>,
    handles: Rc<RefCell<Vec<u64>>>,
    next: Rc<RefCell<u64>>,
}

impl Rig {
    fn new() -> Rig {
        Rig {
            calls: Rc::new(RefCell::new(Vec::new())),
            clears: Rc::new(RefCell::new(Vec::new())),
            waits: Rc::new(RefCell::new(Vec::new())),
            callbacks: Rc::new(RefCell::new(Vec::new())),
            handles: Rc::new(RefCell::new(Vec::new())),
            next: Rc::new(RefCell::new(100)),
        }
    }

    /// Build the closure under test with wait 500 (the VERBATIM
    /// value of the real call site — zen-settings.js:664; the port
    /// owns no constant).
    fn debounce_fn(&self) -> Box<dyn FnMut(u64)> {
        let calls = Rc::clone(&self.calls);
        let clears = Rc::clone(&self.clears);
        let waits = Rc::clone(&self.waits);
        let callbacks = Rc::clone(&self.callbacks);
        let handles = Rc::clone(&self.handles);
        let next = Rc::clone(&self.next);
        debounce(
            move |handle| calls.borrow_mut().push(handle),
            500,
            move |id: u64| clears.borrow_mut().push(id),
            move |wait_arg: u64, cb: Box<dyn FnMut()>| -> u64 {
                waits.borrow_mut().push(wait_arg);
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
}

/// D1: the trailing edge — the call schedules ONLY: main does NOT run
/// on the call (P2.1), exactly one arm with the VERBATIM wait (P2.2 +
/// P2.3).
#[test]
fn trailing_edge_no_immediate_execution() {
    let rig = Rig::new();
    let mut f = rig.debounce_fn();
    f(42);
    assert!(rig.calls.borrow().is_empty(), "D1: main NOT run on call");
    assert_eq!(*rig.waits.borrow(), vec![500], "D1: wait VERBATIM");
    assert_eq!(rig.callbacks.borrow().len(), 1, "D1: one arm");
}

/// D2: the QUIRK witness (port side) — the FIRST call has an
/// UNDEFINED timerFlag (`let timerFlag;` — no initializer): JS calls
/// clearTimeout(undefined) UNCONDITIONALLY (P2.4/P2.10 — the spec
/// treats the non-number argument as a no-op); the port SKIPS the leg
/// on None (the marketplace timeout_slot guard precedent — the
/// divergence is unobservable). Witness: the clear log is EMPTY
/// after the first call.
#[test]
fn first_call_skips_clear_on_none() {
    let rig = Rig::new();
    let mut f = rig.debounce_fn();
    f(1);
    assert!(rig.clears.borrow().is_empty(), "D2: no clear leg on None");
    assert_eq!(*rig.handles.borrow(), vec![100], "D2: armed with 100");
}

/// D3: clear-before-set — the SECOND call clears the FIRST handle
/// BEFORE the new arm (P2.5): the clear log carries id 100 at the
/// second call; two arms total.
#[test]
fn clear_before_set_second_call() {
    let rig = Rig::new();
    let mut f = rig.debounce_fn();
    f(1);
    f(2);
    assert_eq!(*rig.clears.borrow(), vec![100], "D3: cleared the FIRST id");
    assert_eq!(rig.callbacks.borrow().len(), 2, "D3: two arms");
    assert_eq!(*rig.handles.borrow(), vec![100, 101], "D3: fresh handles");
}

/// D4: the cleared callback never fires — the port cancelled it via
/// the seam (P2.9 host-side: the rig, acting as the host, never
/// fires the cancelled callback); firing the LATEST one runs main
/// with the LATEST handle (P2.7 + P2.8 — per-call capture).
#[test]
fn latest_callback_fires_latest_handle() {
    let rig = Rig::new();
    let mut f = rig.debounce_fn();
    f(11); // cb0 — cancelled by the next call
    f(22); // cb1 — the survivor
    rig.fire(1); // fire the LATEST recorded callback
    assert_eq!(*rig.calls.borrow(), vec![22], "D4: latest handle won");
    assert_eq!(rig.callbacks.borrow().len(), 1, "D4: cb0 remains un-fired");
}

/// D5: rapid-fire — three calls: two clears (the two superseded
/// handles), three arms, ONE pending survivor (P2.12-P2.14: the last
/// args win — the rig fires only the latest).
#[test]
fn rapid_fire_last_wins() {
    let rig = Rig::new();
    let mut f = rig.debounce_fn();
    f(1);
    f(2);
    f(3);
    assert_eq!(
        *rig.clears.borrow(),
        vec![100, 101],
        "D5: superseded cleared"
    );
    assert_eq!(rig.callbacks.borrow().len(), 3, "D5: three arms");
    rig.fire(2); // the host fires ONLY the survivor
    assert_eq!(*rig.calls.borrow(), vec![3], "D5: last args win");
}

/// D6: main is SHARED across the per-call callbacks (the Rc/RefCell
/// wrap — the marketplace warn_fn precedent): firing cb0 after cb1
/// still runs main with cb0's OWN handle (the per-call capture
/// survives the shared main).
#[test]
fn shared_main_keeps_per_call_capture() {
    let rig = Rig::new();
    let mut f = rig.debounce_fn();
    f(11);
    f(22);
    // (a synthetic host that fires BOTH — the clear cancelled cb0 in
    // reality, but the callback itself stays callable: the witness
    // is the per-call handle capture, not the cancel.)
    rig.fire(1); // cb1 (handles: 11 -> 22)
    rig.fire(0); // cb0
    assert_eq!(*rig.calls.borrow(), vec![22, 11], "D6: per-call handles");
}

/// D7: the wait passthrough is stable across re-arms — every arm
/// receives the SAME verbatim wait (the port owns no constant).
#[test]
fn wait_passthrough_stable() {
    let rig = Rig::new();
    let mut f = rig.debounce_fn();
    f(1);
    f(2);
    f(3);
    assert_eq!(*rig.waits.borrow(), vec![500, 500, 500], "D7: stable wait");
}

/// D8: the slot tracks the LATEST handle — after two calls the clear
/// leg of a THIRD call cancels the SECOND handle (not the first):
/// the state machine advances one handle per call (the JS
/// `timerFlag = setTimeout(...)` reassignment, per call).
#[test]
fn slot_tracks_latest_handle() {
    let rig = Rig::new();
    let mut f = rig.debounce_fn();
    f(1);
    f(2);
    f(3);
    let clears = rig.clears.borrow();
    assert_eq!(clears.len(), 2, "D8: one clear per superseding call");
    assert_eq!(clears[0], 100, "D8: first clear cancels the first");
    assert_eq!(clears[1], 101, "D8: second clear cancels the SECOND");
}
