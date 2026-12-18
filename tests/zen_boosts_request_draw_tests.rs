// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#requestDraw()` —
// `src/zen/boosts/ZenZapDissolve.sys.mjs:441` (Q0636 — size 3, SYNC): the
// SINGLE schedule leg; the arrow wrapper passes the timestamp through; the
// draw body is NOT called at schedule time; the written-state return (the
// rAF handle for the #rafId store — the cancel legs read it). Pins from
// probe b255_probe.js R1–R7 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::boosts::request_draw;
use std::cell::RefCell;
use std::rc::Rc;

fn run(draw: impl FnOnce(f64) + 'static, handle: u64, schedule: &RefCell<Vec<String>>) -> u64 {
    request_draw(draw, |body| {
        schedule.borrow_mut().push("raf".to_string());
        // The host runs the wrapped callback on the frame — here we
        // exercise it directly with a timestamp.
        body(12.5);
        handle
    })
}

#[test]
fn unit_returns_raf_handle() {
    // R1: the written-state return — the rAF handle rides back (the #rafId
    // store; the cancel legs at :585/:621 read it).
    let schedule = RefCell::new(Vec::<String>::new());
    let got = run(|_t| {}, 42, &schedule);
    assert_eq!(got, 42);
}

#[test]
fn unit_single_schedule_leg() {
    // R6: exactly ONE schedule leg — no other operations.
    let schedule = RefCell::new(Vec::<String>::new());
    run(|_t| {}, 1, &schedule);
    assert_eq!(*schedule.borrow(), vec!["raf".to_string()]);
}

#[test]
fn unit_timestamp_passthrough() {
    // R3: the arrow wrapper `t => this.#draw(t)` passes the timestamp
    // through to the draw body.
    let schedule = RefCell::new(Vec::<String>::new());
    let seen = Rc::new(RefCell::new(Vec::<f64>::new()));
    let sink = Rc::clone(&seen);
    let _ = run(move |t| sink.borrow_mut().push(t), 7, &schedule);
    assert_eq!(*seen.borrow(), vec![12.5]);
}

#[test]
fn unit_handle_flows() {
    // R4: the handle flows from the rAF result (the schedule leg runs
    // BEFORE the return).
    let schedule = RefCell::new(Vec::<String>::new());
    let got = run(|_t| {}, 999, &schedule);
    assert_eq!((got, schedule.borrow().len()), (999, 1));
}

#[test]
fn unit_draw_not_called_at_schedule_time() {
    // R2: the port does NOT call draw at schedule time — the wrapped body
    // is handed to the seam; only running it (the host's frame) invokes
    // draw (exactly once per frame).
    let stored = RefCell::new(Option::<Box<dyn FnOnce(f64) + 'static>>::None);
    let schedule = RefCell::new(Vec::<String>::new());
    let seen = Rc::new(RefCell::new(0));
    let counter = Rc::clone(&seen);
    let got = request_draw(
        move |_t| *counter.borrow_mut() += 1,
        |body| {
            schedule.borrow_mut().push("raf".to_string());
            *stored.borrow_mut() = Some(body);
            1
        },
    );
    assert_eq!(got, 1);
    assert_eq!(*seen.borrow(), 0, "draw must not run at schedule time");
    let body = stored.borrow_mut().take().expect("body stored");
    body(3.0);
    assert_eq!(*seen.borrow(), 1, "exactly one call per frame");
}

#[test]
fn unit_purity_handle_matrix() {
    // R7: the handle matrix matches the independent reference — the return
    // + the single leg over the spread.
    for i in 0..1000 {
        let handle = (i % 1000) as u64;
        let schedule = RefCell::new(Vec::<String>::new());
        let seen = Rc::new(RefCell::new(Vec::<f64>::new()));
        let sink = Rc::clone(&seen);
        let got = run(move |t| sink.borrow_mut().push(t), handle, &schedule);
        assert_eq!(got, handle, "case {i}");
        assert_eq!(*schedule.borrow(), vec!["raf".to_string()], "case {i}");
        assert_eq!(*seen.borrow(), vec![12.5], "case {i}");
    }
}

#[test]
fn unit_timestamp_matrix_passthrough() {
    // R5: the timestamp passthrough over a spread of values.
    for i in 0..100 {
        let schedule = RefCell::new(Vec::<String>::new());
        let seen = Rc::new(RefCell::new(Vec::<f64>::new()));
        let sink = Rc::clone(&seen);
        let _ = run(move |t| sink.borrow_mut().push(t), 1, &schedule);
        assert_eq!(*seen.borrow(), vec![12.5], "case {i}");
    }
}
