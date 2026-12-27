// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B258 (2026-12-27): backs queue Q0765 init --
// original src/zen/common/modules/ZenStartup.mjs:30 (method body
// :30-33: TWO consecutive calls -- openWatermark (:31, the DONE unit
// B250 watermark.rs:90) + #zenInitBrowserLayout (:32, the DONE unit
// B257 of this house). Ground truth: probe b258_probe.js 7/7 (this
// file backs pins P1.1-P1.7). Size 4 -- the floor-7 set stands alone
// (the body is TWO calls -- NO switch/match, the GOAL section 3
// per-branch rule is NOT engaged). The pins fold 1:1 (the happy-path
// pair sequence, the source order, the single fire per seam, the
// no-extra convergence, the per-call statelessness, the shared
// witness, the zero-argument mirror).
// State: Rc<RefCell> witness -- the closures clone the Rc (the B246
// t4 uniformity); NO 'static boundary -- both seams are FnOnce
// consumed at the TOP level (the B252 lesson: FnOnce needs NO mut;
// the B257 top-level-unbounded rule). The NO-guard note: the
// hasInitializedLayout carrier lives INSIDE the layout port (B257)
// -- the entry itself is STATELESS (each call fires its own pair).
// run_port -- the ELEVENTH confirmation (E0700 has not recurred
// since B246 t4).
#![forbid(unsafe_code)]
use rewritten_rust::zen::common::zen_startup::init;
use std::cell::RefCell;
use std::rc::Rc;

struct Witness {
    events: Vec<String>,
}

fn witness() -> Rc<RefCell<Witness>> {
    Rc::new(RefCell::new(Witness { events: Vec::new() }))
}

/// Runs the port once against a shared witness; the seams are BUILT
/// HERE and consumed by the call (the B248-B257 run_port pattern).
/// Every seam closure clones the Rc (uniformity -- the B256 pattern).
fn run_port(w: &Rc<RefCell<Witness>>) {
    let w_open = Rc::clone(w);
    let w_layout = Rc::clone(w);
    init(
        move || {
            // JS: this.openWatermark(); (:31)
            w_open
                .borrow_mut()
                .events
                .push(String::from("open_watermark"));
        },
        move || {
            // JS: this.#zenInitBrowserLayout(); (:32)
            w_layout
                .borrow_mut()
                .events
                .push(String::from("init_browser_layout"));
        },
    );
}

const P1_EXPECTED: [&str; 2] = ["open_watermark", "init_browser_layout"];

#[test]
fn t1_happy_path_pair_sequence() {
    // P1.1: the entry fires BOTH calls -- the witness records the
    // pair EXACTLY in the source order (NO carrier writes at this
    // level -- the guard lives inside the layout port, B257).
    let w = witness();
    run_port(&w);
    let log = w.borrow();
    assert_eq!(log.events, P1_EXPECTED);
}

#[test]
fn t2_source_order_open_before_layout() {
    // P1.2: the SOURCE order (:31 openWatermark BEFORE :32
    // #zenInitBrowserLayout) -- the MozBeforeInitialXULLayout entry
    // opens the watermark FIRST; the indices pin the order.
    let w = witness();
    run_port(&w);
    let log = w.borrow();
    assert_eq!(log.events.len(), 2);
    assert_eq!(log.events[0], "open_watermark");
    assert_eq!(log.events[1], "init_browser_layout");
}

#[test]
fn t3_single_fire_per_seam() {
    // P1.3: each seam fires EXACTLY ONCE -- the FnOnce seams are
    // MOVED into the port and consumed by the call (a second call
    // would NOT compile; the witness counts the single fire).
    let w = witness();
    run_port(&w);
    let log = w.borrow();
    let open = log.events.iter().filter(|e| *e == "open_watermark").count();
    let layout = log
        .events
        .iter()
        .filter(|e| *e == "init_browser_layout")
        .count();
    assert_eq!(open, 1);
    assert_eq!(layout, 1);
}

#[test]
fn t4_no_extra_events() {
    // P1.4: convergence -- the entry adds NOTHING of its own: the
    // witness holds EXACTLY the two labels (no interleaving, no
    // payload events, no duplicates beyond the expected pair).
    let w = witness();
    run_port(&w);
    let log = w.borrow();
    assert_eq!(log.events.len(), 2);
    for e in log.events.iter() {
        assert!(P1_EXPECTED.contains(&e.as_str()));
    }
}

#[test]
fn t5_per_call_stateless() {
    // P1.5: per-call semantics: the entry is STATELESS (NO carrier
    // here -- the guard lives inside the layout port, B257): TWO
    // calls fire the pair TWICE (the events DOUBLE -- the contrast
    // with the B257 t7 guard idempotence).
    let w = witness();
    run_port(&w);
    run_port(&w);
    let log = w.borrow();
    assert_eq!(log.events.len(), 4);
    assert_eq!(log.events[0], "open_watermark");
    assert_eq!(log.events[1], "init_browser_layout");
    assert_eq!(log.events[2], "open_watermark");
    assert_eq!(log.events[3], "init_browser_layout");
}

#[test]
fn t6_shared_witness_one_record() {
    // P1.6: the TWO closure seams share ONE witness through the Rc
    // clones (the B246 t4 uniformity): both labels land in the SAME
    // record -- no separate witnesses, no lost events (the seams
    // are consumed SYNCHRONOUSLY -- no 'static boundary needed,
    // the B252/B257 top-level class).
    let w = witness();
    run_port(&w);
    let log = w.borrow();
    assert!(log.events.contains(&String::from("open_watermark")));
    assert!(log.events.contains(&String::from("init_browser_layout")));
}

#[test]
fn t7_zero_arg_mirror() {
    // P1.7: the JS calls take NO arguments and return NOTHING --
    // the witness labels are BARE (no ":" payload); the port
    // signature carries the TWO seams ONLY (NO data parameters --
    // nothing fabricated; the host wires the seams to the full
    // ports with their own seams).
    let w = witness();
    run_port(&w);
    let log = w.borrow();
    for e in log.events.iter() {
        assert!(!e.contains(':'));
    }
    assert_eq!(log.events, P1_EXPECTED);
}
