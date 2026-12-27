// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B251 (2026-12-27): backs queue Q0772 closeWatermark --
// original src/zen/common/modules/ZenStartup.mjs:157 (method
// body :157-186). Ground truth: probe b251_probe.js 7/7 (this
// file backs pins P1.1-P1.7). Size 30 > 20 BUT the body has NO
// switch/match (gate-if + two boxed continuations) -- the GOAL
// section 3 per-branch rule names switch/match branches ONLY,
// so the floor-7 set stands alone. The pins fold 1:1 (the
// gate-true full sequence with ordering, the gate-false skip
// of animate while remove/rAF stay UNCONDITIONAL, the VERBATIM
// animate args, the .then cleanup loop, the rAF resize
// dispatch, the empty-cleanup edge, the two-call purity).
// State: Rc<RefCell> witness (the + 'static seam bounds of the
// port -- the boxed continuations capture the seams -- force
// OWNED Rc clones instead of the &RefCell of B246 t4; the
// Rc-clone-per-closure pattern is the B241 precedent). The
// boxed continuations are STORED by the seams and RUN by the
// test helpers (run_then / run_raf model the host-side promise
// resolution and the rAF frame timing). The seam closures are
// BUILT INSIDE run_port and consumed by the call (the
// B248/B249/B250 run_port pattern -- E0700 discipline).
#![forbid(unsafe_code)]
use rewritten_rust::zen::common::close_watermark;
use std::cell::RefCell;
use std::rc::Rc;

struct Witness {
    events: Vec<String>,
    anim_calls: Vec<(String, (f64, f64), f64)>,
    boxed_then: Option<Box<dyn FnOnce()>>,
    boxed_raf: Option<Box<dyn FnOnce()>>,
}

fn witness() -> Rc<RefCell<Witness>> {
    Rc::new(RefCell::new(Witness {
        events: Vec::new(),
        anim_calls: Vec::new(),
        boxed_then: None,
        boxed_raf: None,
    }))
}

/// Runs the port once against a shared witness; ALL seam
/// closures are BUILT HERE (each with its OWN Rc clone -- the
/// B241 pattern) and consumed by the call. The animate seam
/// STORES the boxed .then continuation; the rAF seam STORES
/// the boxed frame callback; the test helpers run them.
fn run_port(w: &Rc<RefCell<Witness>>, gate: bool, cleanup_elements: Vec<u64>) {
    let w_remove = Rc::clone(w);
    let remove_seam = move |name: &'static str| {
        w_remove.borrow_mut().events.push(format!("remove:{name}"));
    };
    let w_anim = Rc::clone(w);
    let anim_seam = move |sel: &str, opacity: (f64, f64), dur: f64, boxed: Box<dyn FnOnce()>| {
        let mut log = w_anim.borrow_mut();
        log.events.push(format!("animate:{sel}"));
        log.anim_calls.push((sel.to_string(), opacity, dur));
        log.boxed_then = Some(boxed);
    };
    let w_query = Rc::clone(w);
    let elements = cleanup_elements.clone();
    let query_seam = move |sel: &str| {
        w_query
            .borrow_mut()
            .events
            .push(format!("cleanup_query:{sel}"));
        elements.clone()
    };
    let w_prop = Rc::clone(w);
    let prop_seam = move |handle: u64, prop: &'static str| {
        w_prop
            .borrow_mut()
            .events
            .push(format!("remove_prop:{handle}:{prop}"));
    };
    let w_raf = Rc::clone(w);
    let raf_seam = move |boxed: Box<dyn FnOnce()>| {
        let mut log = w_raf.borrow_mut();
        log.events.push("raf".to_string());
        log.boxed_raf = Some(boxed);
    };
    let w_disp = Rc::clone(w);
    let disp_seam = move |name: &'static str| {
        w_disp.borrow_mut().events.push(format!("dispatch:{name}"));
    };
    close_watermark(
        gate,
        remove_seam,
        anim_seam,
        query_seam,
        prop_seam,
        raf_seam,
        disp_seam,
    );
}

/// Runs the STORED .then continuation (the host-side promise
/// resolution -- the borrow is RELEASED before the call: the
/// continuation re-enters the witness through the seam
/// closures).
fn run_then(w: &Rc<RefCell<Witness>>) {
    let cb = w.borrow_mut().boxed_then.take();
    if let Some(cb) = cb {
        cb();
    }
}

/// Runs the STORED rAF frame callback (the host-side frame
/// timing; same borrow-release discipline as run_then).
fn run_raf(w: &Rc<RefCell<Witness>>) {
    let cb = w.borrow_mut().boxed_raf.take();
    if let Some(cb) = cb {
        cb();
    }
}

#[test]
fn t1_gate_true_full_sequence_with_ordering() {
    // P1.1: gate true -> the FULL JS sequence in source order:
    // remove (:158 FIRST), animate (:163), rAF (:183 LAST); the
    // animate call carries the VERBATIM opacity pair and
    // duration (t3 pins the full args); the .then continuation
    // is STORED (t4 runs it).
    let w = witness();
    run_port(&w, true, vec![4, 5]);
    let log = w.borrow();
    assert_eq!(log.events.len(), 3);
    assert_eq!(log.events[0], "remove:zen-before-loaded");
    assert!(log.events[1].starts_with("animate:"));
    assert_eq!(log.events[2], "raf");
    assert_eq!(log.anim_calls.len(), 1);
    assert_eq!(log.anim_calls[0].1, (0.0, 1.0));
    assert_eq!(log.anim_calls[0].2, 0.1);
    assert!(log.boxed_then.is_some());
}

#[test]
fn t2_gate_false_skips_animate_keeps_remove_and_raf() {
    // P1.2: gate false -> removeAttribute STILL fires (:158 is
    // UNCONDITIONAL -- BEFORE the gate; the asymmetry vs
    // openWatermark's false-branch-only removal), NO animate
    // (the :159 gate skips it), and the rAF block (:183-185)
    // STILL fires -- it lives OUTSIDE the gate.
    let w = witness();
    run_port(&w, false, vec![4, 5]);
    let log = w.borrow();
    assert_eq!(log.events, vec!["remove:zen-before-loaded", "raf"]);
    assert!(log.anim_calls.is_empty());
    assert!(log.boxed_then.is_none());
    assert!(log.boxed_raf.is_some());
}

#[test]
fn t3_animate_args_verbatim() {
    // P1.3: the animate seam receives the VERBATIM selector
    // (:160-167 -- ignore list + the "), #urlbar,
    // #tabbrowser-tabbox > *" suffix -- DIFFERENT from
    // openWatermark's suffix), the VERBATIM opacity pair
    // (0.0, 1.0) (JS :169 [0, 1]) and the VERBATIM duration
    // 0.1 (:172).
    let w = witness();
    run_port(&w, true, vec![]);
    let log = w.borrow();
    assert_eq!(log.anim_calls.len(), 1);
    let (sel, opacity, dur) = &log.anim_calls[0];
    assert_eq!(
        sel,
        "#browser > *:not(#zen-toast-container, #zen-browser-background), #urlbar, #tabbrowser-tabbox > *"
    );
    assert_eq!(*opacity, (0.0, 1.0));
    assert_eq!(*dur, 0.1);
}

#[test]
fn t4_then_continuation_cleanup_loop() {
    // P1.4: running the STORED .then continuation (host-side
    // promise resolution) -> the cleanup loop (:176-180)
    // queries the CLEANUP selector (VERBATIM "#browser > *,
    // #urlbar, #tabbrowser-tabbox > *" -- NO :not() wrapper)
    // and calls remove_property(elem, "opacity") per element
    // (VERBATIM property name, handles in query order).
    let w = witness();
    run_port(&w, true, vec![8, 2]);
    run_then(&w);
    let log = w.borrow();
    assert!(log
        .events
        .contains(&"cleanup_query:#browser > *, #urlbar, #tabbrowser-tabbox > *".to_string()));
    let props: Vec<String> = log
        .events
        .iter()
        .filter(|e| e.starts_with("remove_prop:"))
        .map(|e| e.split(':').nth(1).unwrap().to_string())
        .collect();
    assert_eq!(props, vec!["8", "2"]);
}

#[test]
fn t5_raf_continuation_dispatches_resize() {
    // P1.5: running the STORED rAF callback -> dispatch_event
    // receives the VERBATIM "resize" EXACTLY ONCE (JS :184 --
    // the layout-recalculation dispatch; the port-side comment
    // mirrors the JS trailing comment).
    let w = witness();
    run_port(&w, true, vec![]);
    run_raf(&w);
    let log = w.borrow();
    let dispatches: Vec<&str> = log
        .events
        .iter()
        .filter(|e| e.starts_with("dispatch:"))
        .map(|e| &e[9..])
        .collect();
    assert_eq!(dispatches, vec!["resize"]);
}

#[test]
fn t6_empty_cleanup_match_zero_removals() {
    // P1.6: zero matched elements in the cleanup loop -> the
    // cleanup query STILL fires (unconditional inside the
    // continuation) but ZERO remove_property calls.
    let w = witness();
    run_port(&w, true, vec![]);
    run_then(&w);
    let log = w.borrow();
    assert!(log.events.iter().any(|e| e.starts_with("cleanup_query:")));
    assert!(!log.events.iter().any(|e| e.starts_with("remove_prop:")));
}

#[test]
fn t7_purity_two_independent_calls() {
    // P1.7: two INDEPENDENT calls (gate true) -> EACH fires
    // the full sequence ONCE in order (remove + animate + raf
    // twice each -- no hidden state); the STORED callbacks
    // belong to the LAST call and fire exactly once each.
    let w = witness();
    run_port(&w, true, vec![1]);
    run_port(&w, true, vec![1]);
    {
        let log = w.borrow();
        let kinds: Vec<&str> = log
            .events
            .iter()
            .map(|e| {
                if e.starts_with("animate:") {
                    "animate"
                } else if e == "raf" {
                    "raf"
                } else if e.starts_with("remove:") {
                    "remove"
                } else {
                    "other"
                }
            })
            .collect();
        assert_eq!(
            kinds,
            vec!["remove", "animate", "raf", "remove", "animate", "raf"]
        );
    }
    run_then(&w);
    run_raf(&w);
    let log = w.borrow();
    assert_eq!(
        log.events
            .iter()
            .filter(|e| e.starts_with("cleanup_query:"))
            .count(),
        1
    );
    assert_eq!(
        log.events
            .iter()
            .filter(|e| e.starts_with("dispatch:"))
            .count(),
        1
    );
}
