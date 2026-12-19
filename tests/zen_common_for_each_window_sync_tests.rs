// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room units under test: `forEachWindowSync()` —
// `src/zen/common/modules/ZenCommonUtils.mjs:67-78` (Q0734): the
// synchronous window iteration of the `nsZenMultiWindowFeature`
// class. Pins from probe b309_probe.js (30/30 — Node v24
// host-language reimplementation; NOT original-code runs). The
// static `browsers` getter (:31-33 — Services.wm.getEnumerator) is
// host state — the tests pass the slice; the async twin Q0733
// `forEachWindow` (:54) is the standing B269 async-class deferral.
use rewritten_rust::zen::common::{for_each_window_sync, WindowCarrier};
use std::cell::RefCell;

fn open() -> WindowCarrier {
    WindowCarrier { closed: false }
}

fn closed() -> WindowCarrier {
    WindowCarrier { closed: true }
}

/// A sink that records every console.error value.
fn err_sink<'a>(log: &'a RefCell<Vec<String>>) -> impl FnMut(&str) + 'a {
    move |e: &str| log.borrow_mut().push(e.to_string())
}

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_basic_iteration_order() {
    // P1: three open windows — the callback runs for each, in order.
    let seen = RefCell::new(Vec::<bool>::new());
    let log = RefCell::new(Vec::<String>::new());
    for_each_window_sync(
        &[open(), open(), open()],
        &mut |_w: &WindowCarrier| {
            seen.borrow_mut().push(true);
            Ok(())
        },
        err_sink(&log),
    );
    assert_eq!(seen.borrow().len(), 3);
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_closed_skip() {
    // P2/P3: the closed window is skipped; the loop continues.
    let seen = RefCell::new(0usize);
    let log = RefCell::new(Vec::<String>::new());
    for_each_window_sync(
        &[open(), closed(), open()],
        &mut |_w: &WindowCarrier| {
            seen.replace_with(|n| *n + 1);
            Ok(())
        },
        err_sink(&log),
    );
    assert_eq!(*seen.borrow(), 2);
    // All-closed and empty lists: zero calls, zero errors.
    let mut n = 0usize;
    for_each_window_sync(
        &[closed(), closed()],
        &mut |_w: &WindowCarrier| {
            n += 1;
            Ok(())
        },
        err_sink(&log),
    );
    assert_eq!(n, 0);
    for_each_window_sync(&[], &mut |_w: &WindowCarrier| Ok(()), err_sink(&log));
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_throw_per_iteration_continues() {
    // P4: the try is PER-ITERATION — a throwing callback on windows 1
    // and 3 logs both throws and the loop still reaches window 3.
    let seen = RefCell::new(0usize);
    let log = RefCell::new(Vec::<String>::new());
    for_each_window_sync(
        &[open(), open(), open()],
        &mut |_w: &WindowCarrier| {
            let n = *seen.borrow() + 1;
            seen.replace(n);
            if n == 1 || n == 3 {
                Err(format!("boom-{}", n))
            } else {
                Ok(())
            }
        },
        err_sink(&log),
    );
    assert_eq!(*seen.borrow(), 3);
    let errs = log.borrow();
    assert_eq!(errs.len(), 2);
    assert_eq!(errs[0], "boom-1");
    assert_eq!(errs[1], "boom-3");
}

#[test]
fn unit_throw_value_verbatim() {
    // P5: the thrown value rides the String seam VERBATIM (the
    // console.error(e) leg receives what was thrown — the host
    // closure stringifies; here the value IS the string).
    let log = RefCell::new(Vec::<String>::new());
    for_each_window_sync(
        &[open()],
        &mut |_w: &WindowCarrier| Err("string-err".to_string()),
        err_sink(&log),
    );
    assert_eq!(log.borrow().as_slice(), ["string-err"]);
}

#[test]
fn unit_two_throws_each_caught() {
    // P15: two consecutive throws — each caught separately, the loop
    // completes both iterations.
    let log = RefCell::new(Vec::<String>::new());
    for_each_window_sync(
        &[open(), open()],
        &mut |_w: &WindowCarrier| Err("x".to_string()),
        err_sink(&log),
    );
    assert_eq!(log.borrow().as_slice(), ["x", "x"]);
}

#[test]
fn unit_no_error_on_normal_iterations() {
    // P7/P8: the callback return value is ignored (Ok is all there
    // is); console.error NEVER fires on normal iterations.
    let log = RefCell::new(Vec::<String>::new());
    let mut n = 0usize;
    for_each_window_sync(
        &[open(), open()],
        &mut |_w: &WindowCarrier| {
            n += 1;
            Ok(())
        },
        err_sink(&log),
    );
    assert_eq!(n, 2);
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_interleaving_sequence() {
    // P9: window 1 open -> callback + throw; window 2 CLOSED -> no
    // event; windows 3-4 open -> callback. The event sequence:
    // cb | err | cb | cb.
    let events = RefCell::new(Vec::<String>::new());
    for_each_window_sync(
        &[open(), closed(), open(), open()],
        &mut |_w: &WindowCarrier| {
            events.borrow_mut().push("cb".to_string());
            if events.borrow().len() == 1 {
                Err("mid-throw".to_string())
            } else {
                Ok(())
            }
        },
        &mut |e: &str| events.borrow_mut().push(format!("err:{}", e)),
    );
    assert_eq!(
        events.borrow().join("|"),
        "cb|err:mid-throw|cb|cb",
        "sequence: {:?}",
        events.borrow()
    );
}

#[test]
fn unit_closed_window_reaches_no_callback() {
    // P14: a closed window never reaches the callback — a throwing
    // callback is UNREACHABLE for it (the closed read precedes).
    let log = RefCell::new(Vec::<String>::new());
    let mut n = 0usize;
    for_each_window_sync(
        &[closed()],
        &mut |_w: &WindowCarrier| {
            n += 1;
            Err("unreachable-for-closed".to_string())
        },
        err_sink(&log),
    );
    assert_eq!(n, 0);
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_carrier_contents_pass_to_callback() {
    // P11/P12 (mirror): the callback receives the carrier BY
    // REFERENCE with its contents; the closed read happens before
    // the callback (open carrier observed).
    let seen = RefCell::new(Vec::<WindowCarrier>::new());
    for_each_window_sync(
        &[open(), closed(), open()],
        &mut |w: &WindowCarrier| {
            seen.borrow_mut().push(*w);
            Ok(())
        },
        &mut |_e: &str| {},
    );
    assert_eq!(seen.borrow().as_slice(), [open(), open()]);
}

#[test]
fn unit_mixed_throw_and_normal() {
    // P4/P9 blend: throw on window 2 only — the callback pushes
    // "cb" BEFORE throwing, so the sequence is cb(1) | cb(2) |
    // err | cb(3): window 3 still runs (the loop continues).
    let events = RefCell::new(Vec::<String>::new());
    for_each_window_sync(
        &[open(), open(), open()],
        &mut |_w: &WindowCarrier| {
            let n = events.borrow().iter().filter(|e| *e == "cb").count() + 1;
            events.borrow_mut().push("cb".to_string());
            if n == 2 {
                Err("only-middle".to_string())
            } else {
                Ok(())
            }
        },
        &mut |e: &str| events.borrow_mut().push(format!("err:{}", e)),
    );
    assert_eq!(
        events.borrow().join("|"),
        "cb|cb|err:only-middle|cb",
        "sequence: {:?}",
        events.borrow()
    );
}

#[test]
fn unit_single_window_throw_then_continue() {
    // P4 edge: single-window list, throwing callback — the error
    // logs, the loop ends cleanly (no propagation).
    let log = RefCell::new(Vec::<String>::new());
    for_each_window_sync(
        &[open()],
        &mut |_w: &WindowCarrier| Err("solo".to_string()),
        err_sink(&log),
    );
    assert_eq!(log.borrow().as_slice(), ["solo"]);
}

#[test]
fn unit_purity_x1000() {
    // P13: the iteration is PURE — 1000 identical runs, same
    // observable sequence (2 open windows seen, 1 closed skipped).
    for _ in 0..1000 {
        let seen = RefCell::new(0usize);
        let log = RefCell::new(Vec::<String>::new());
        for_each_window_sync(
            &[open(), closed(), open()],
            &mut |_w: &WindowCarrier| {
                seen.replace_with(|n| *n + 1);
                Ok(())
            },
            err_sink(&log),
        );
        assert_eq!(*seen.borrow(), 2);
        assert!(log.borrow().is_empty());
    }
}
