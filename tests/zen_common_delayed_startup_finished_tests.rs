// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B256 (2026-12-27): backs queue Q0770 delayedStartupFinished --
// original src/zen/common/modules/ZenStartup.mjs:111 (method body
// :111-143). Ground truth: probe b256_probe.js 7/7 (this file backs
// pins P1.1-P1.7). Size 33 > 20 -- BUT the body has NO switch/match
// (single gate-if on the hasAttribute leg): the GOAL section 3
// per-branch rule names switch/match branches ONLY, so the floor-7
// set stands alone. The pins fold 1:1 (the happy-path full sequence,
// the FALSE-gate focus skip, the never-settling lazy registration,
// the fired-timer literal + continuation, the undefined/no-element
// fallback convergence, the per-call resolve x2, the reject-path
// catch-then chain).
// State: Rc<RefCell> witness -- the 'static boundary EXISTS here
// (the B150 boxed 'static callback captures ALL beat-seams -- the
// zen_folder.rs:847 same-name precedent; the places_rebuilt_then and
// invalidate seams are boxed further), so EVERY seam closure clones
// the Rc (the B246 t4 'static-side class -- clone-per-closure). The
// isReady field write (:127) is the Rc<RefCell<bool>> CARRIER (the
// B246 'static-boundary doctrine -- the &mut bool DIRECT shape is
// unavailable inside the boxed callback) -- asserted as a VALUE
// (the B253 carrier class), never an event. run_port -- the NINTH
// confirmation (E0700 has not recurred since B246 t4).
#![forbid(unsafe_code)]
use rewritten_rust::zen::common::delayed_startup_finished;
use std::cell::RefCell;
use std::rc::Rc;

struct Witness {
    events: Vec<String>,
}

fn witness() -> Rc<RefCell<Witness>> {
    Rc::new(RefCell::new(Witness { events: Vec::new() }))
}

/// The rebuild-promise mode of the PlacesToolbar leg (:134-140):
/// Resolve -- promiseRebuilt() resolves; Reject -- it rejects (the
/// catch leg fires); Undefined -- it returns undefined (:133 comment,
/// the ?? fallback); NoElement -- the element is absent (the double
/// optional chain yields undefined -- the same fallback).
#[derive(Clone, Copy, PartialEq, Debug)]
enum Rebuild {
    Resolve,
    Reject,
    Undefined,
    NoElement,
}

/// Runs the port once against a shared witness; the seams are BUILT
/// HERE and consumed by the call (the B248-B255 run_port pattern).
/// Every seam closure clones the Rc (the 'static boundary -- the
/// B150 boxed callback captures them all). The timeout box is STORED
/// (registered, never auto-fired -- the mock class); the pins fire
/// it explicitly where needed.
fn run_port(
    w: &Rc<RefCell<Witness>>,
    is_ready: Rc<RefCell<bool>>,
    breakout: bool,
    run_then: bool,
    rebuild: Rebuild,
    timeout_slot: &Rc<RefCell<Option<Box<dyn FnOnce() + 'static>>>>,
) {
    let w_then = Rc::clone(w);
    let w_compact = Rc::clone(w);
    let w_gate = Rc::clone(w);
    let w_focus = Rc::clone(w);
    let w_tabs = Rc::clone(w);
    let w_watermark = Rc::clone(w);
    let w_get_el = Rc::clone(w);
    let w_set_attr = Rc::clone(w);
    let w_resolve = Rc::clone(w);
    let w_timeout = Rc::clone(w);
    let w_slot = Rc::clone(timeout_slot);
    let w_pt = Rc::clone(w);
    let w_inv = Rc::clone(w);
    delayed_startup_finished(
        move |b| {
            w_then
                .borrow_mut()
                .events
                .push("then_registered".to_string());
            if run_then {
                b();
            }
        },
        move || {
            w_compact
                .borrow_mut()
                .events
                .push("compact_init".to_string());
        },
        move |id| {
            let v = breakout;
            w_gate
                .borrow_mut()
                .events
                .push(format!("has_attr:{id}:{v}"));
            v
        },
        move || {
            w_focus.borrow_mut().events.push("focus".to_string());
        },
        move || {
            w_tabs
                .borrow_mut()
                .events
                .push("update_tabs_toolbar".to_string());
        },
        move || {
            w_watermark
                .borrow_mut()
                .events
                .push("close_watermark".to_string());
        },
        move |id| {
            w_get_el.borrow_mut().events.push(format!("get_el:{id}"));
            1 // the opaque u64 handle (the welcome_ops precedent class)
        },
        move |_el, attr, value| {
            // The handle is opaque -- the witness carries the VERBATIM
            // literals only (the element identity rides get_el).
            w_set_attr
                .borrow_mut()
                .events
                .push(format!("set_attr:{attr}:{value}"));
        },
        is_ready,
        move || {
            w_resolve
                .borrow_mut()
                .events
                .push("initialized_resolve".to_string());
        },
        move |b| {
            w_timeout.borrow_mut().events.push("timeout".to_string());
            *w_slot.borrow_mut() = Some(b);
        },
        move |id, cont| {
            w_pt.borrow_mut()
                .events
                .push(format!("places_rebuilt:{id}"));
            if rebuild == Rebuild::Reject {
                // The catch(console.error) leg (:139) -- the fake
                // records it BEFORE the continuation (the chain order).
                w_pt.borrow_mut().events.push("console_error".to_string());
            }
            // The .then() continuation fires (resolve/reject/undefined/
            // no-element all converge -- the fallback class).
            cont();
        },
        move || {
            w_inv.borrow_mut().events.push("invalidate".to_string());
        },
    );
}

const P1_EXPECTED: [&str; 10] = [
    "then_registered",
    "compact_init",
    "has_attr:breakout-extend:true",
    "focus",
    "update_tabs_toolbar",
    "close_watermark",
    "get_el:tabbrowser-arrowscrollbox",
    "set_attr:orient:vertical",
    "initialized_resolve",
    "timeout",
];

fn slot() -> Rc<RefCell<Option<Box<dyn FnOnce() + 'static>>>> {
    Rc::new(RefCell::new(None))
}

#[test]
fn t1_happy_path_full_sequence() {
    // P1.1: promiseInitialized settles + breakout TRUE -- the full body
    // sequence up to the timeout REGISTRATION; the timer callback is
    // NOT fired by the slot (no places_rebuilt yet); the isReady
    // carrier (:127) is TRUE.
    let w = witness();
    let s = slot();
    let ready = Rc::new(RefCell::new(false));
    run_port(&w, Rc::clone(&ready), true, true, Rebuild::Resolve, &s);
    let log = w.borrow();
    assert_eq!(log.events, P1_EXPECTED);
    assert!(*ready.borrow());
    assert!(!log.events.iter().any(|e| e.starts_with("places_rebuilt")));
}

#[test]
fn t2_false_gate_skips_focus_only() {
    // P1.2: breakout FALSE -- the gate (:117) FAILS: NO focus; the rest
    // of the body is UNAFFECTED (the gate wraps ONLY the focus leg).
    let w = witness();
    let s = slot();
    let ready = Rc::new(RefCell::new(false));
    run_port(&w, Rc::clone(&ready), false, true, Rebuild::Resolve, &s);
    let log = w.borrow();
    assert_eq!(log.events.len(), 9);
    assert_eq!(log.events[2], "has_attr:breakout-extend:false");
    assert!(!log.events.iter().any(|e| e == "focus"));
    assert!(log.events.iter().any(|e| e == "update_tabs_toolbar"));
}

#[test]
fn t3_never_settling_lazy_registration() {
    // P1.3: promiseInitialized NEVER settles -- the registration is the
    // ONLY event; the body NEVER runs (the B150 lazy class); the
    // isReady carrier stays FALSE (the :127 write never happens).
    let w = witness();
    let s = slot();
    let ready = Rc::new(RefCell::new(false));
    run_port(&w, Rc::clone(&ready), true, false, Rebuild::Resolve, &s);
    let log = w.borrow();
    assert_eq!(log.events, vec!["then_registered".to_string()]);
    assert!(!*ready.borrow());
}

#[test]
fn t4_fired_timer_literal_and_continuation() {
    // P1.4: the timeout callback FIRES (the slot box runs): the leg
    // records the VERBATIM literal "PlacesToolbar" (:136), the resolve
    // path fires the continuation -- invalidate (:140). Tail = exactly
    // TWO events after the registration sequence.
    let w = witness();
    let s = slot();
    let ready = Rc::new(RefCell::new(false));
    run_port(&w, Rc::clone(&ready), true, true, Rebuild::Resolve, &s);
    if let Some(b) = s.borrow_mut().take() {
        b();
    }
    let log = w.borrow();
    assert_eq!(&log.events[..10], P1_EXPECTED);
    assert_eq!(
        &log.events[10..],
        ["places_rebuilt:PlacesToolbar", "invalidate"]
    );
}

#[test]
fn t5_fallback_convergence_undefined_and_no_element() {
    // P1.5: the fallback class (:133 comment + the optional chain):
    // (a) promiseRebuilt() returns undefined (no rebuild in flight) and
    // (b) the PlacesToolbar element is ABSENT (the double optional
    // chain yields undefined) -- BOTH converge on the ?? fallback: the
    // continuation STILL fires invalidate; the literal is unchanged.
    for mode in [Rebuild::Undefined, Rebuild::NoElement] {
        let w = witness();
        let s = slot();
        let ready = Rc::new(RefCell::new(false));
        run_port(&w, Rc::clone(&ready), true, true, mode, &s);
        if let Some(b) = s.borrow_mut().take() {
            b();
        }
        let log = w.borrow();
        assert_eq!(
            &log.events[10..],
            ["places_rebuilt:PlacesToolbar", "invalidate"],
            "mode {mode:?}"
        );
    }
}

#[test]
fn t6_per_call_resolve_twice() {
    // P1.6: per-call semantics: TWO calls -- each registers and runs
    // its own body; initialized_resolve fires TWICE (once per call);
    // the timeout registers TWICE; the isReady carrier stays TRUE (the
    // second write is unobservable -- the B253 carrier class).
    let w = witness();
    let s = slot();
    let ready = Rc::new(RefCell::new(false));
    run_port(&w, Rc::clone(&ready), true, true, Rebuild::Resolve, &s);
    run_port(&w, Rc::clone(&ready), true, true, Rebuild::Resolve, &s);
    let log = w.borrow();
    assert_eq!(log.events.len(), 20);
    assert_eq!(
        log.events
            .iter()
            .filter(|e| *e == "then_registered")
            .count(),
        2
    );
    assert_eq!(
        log.events
            .iter()
            .filter(|e| *e == "initialized_resolve")
            .count(),
        2
    );
    assert_eq!(log.events.iter().filter(|e| *e == "timeout").count(), 2);
    assert!(*ready.borrow());
}

#[test]
fn t7_reject_path_catch_then_chain() {
    // P1.7: the rebuild REJECTS -- the catch(console.error) leg (:139)
    // records console_error FIRST, then the .then continuation (:140)
    // STILL fires invalidate (the catch swallows -- the chain continues:
    // the :131-133 comment intent -- never duplicate bookmarks).
    let w = witness();
    let s = slot();
    let ready = Rc::new(RefCell::new(false));
    run_port(&w, Rc::clone(&ready), true, true, Rebuild::Reject, &s);
    if let Some(b) = s.borrow_mut().take() {
        b();
    }
    let log = w.borrow();
    assert_eq!(&log.events[..10], P1_EXPECTED);
    assert_eq!(
        &log.events[10..],
        [
            "places_rebuilt:PlacesToolbar",
            "console_error",
            "invalidate"
        ]
    );
}
