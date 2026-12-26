// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B238 (2026-12-27): backs queue Q1376 refreshToolboxWidth --
// original src/zen/library/ZenLibrary.mjs:840 (the private
// `#refreshToolboxWidth()`). Ground truth: probe b238_probe.js
// 27/27 (pins P3.1-P3.5). Complexity 4 <= 20 -- the floor-7 test
// set (the GOAL section 3 rule); the pins fold 1:1 plus t5 (the
// zero-presence leg -- the B358 I10 class) + t6 (the old value
// ignored on success). The B133 skip is the key pin: nav absent
// -> the bounds leg is SKIPPED and the OLD width rides unchanged
// (the JS TypeError recorded NOT fixed). State: Rc<RefCell> leg
// logs (bind-first for EVERY closure capture -- the E0597 lesson,
// b235/b236/b237).
#![forbid(unsafe_code)]
use rewritten_rust::zen::library::refresh_toolbox_width;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn state() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

// P3.1: nav Some(9) -> the bounds leg runs with 9; the width is
// index 2 of the B226 quadruple.
#[test]
fn t1_width_index() {
    let log = state();
    let out = refresh_toolbox_width(
        0.0,
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("nav".to_string());
                Some(9)
            }
        },
        {
            let l = log.clone();
            move |h: u64| {
                l.borrow_mut().push(format!("bounds({})", h));
                (1.0, 2.0, 300.0, 4.0)
            }
        },
    );
    assert_eq!(out, 300.0, "t1 width");
    let snap = log.borrow();
    assert_eq!(
        *snap,
        vec!["nav".to_string(), "bounds(9)".to_string()],
        "t1 order"
    );
}

// P3.2: the width rides VERBATIM (float precision).
#[test]
fn t2_float_verbatim() {
    let out = refresh_toolbox_width(0.0, || Some(1), |_| (1.0, 2.0, 239.5, 4.0));
    assert_eq!(out, 239.5, "t2 float");
}

// P3.3: nav ABSENT -> the bounds leg is SKIPPED; the old width
// rides unchanged (the B133 skip -- the JS TypeError recorded).
#[test]
fn t3_skip_keeps_old() {
    let log = state();
    let out = refresh_toolbox_width(
        120.5,
        {
            let l = log.clone();
            move || {
                l.borrow_mut().push("nav".to_string());
                None
            }
        },
        {
            let l = log.clone();
            move |_h: u64| {
                l.borrow_mut().push("bounds".to_string());
                (1.0, 2.0, 300.0, 4.0)
            }
        },
    );
    assert_eq!(out, 120.5, "t3 old kept");
    let snap = log.borrow();
    assert_eq!(*snap, vec!["nav".to_string()], "t3 bounds silent");
}

// P3.4: top/left/height IGNORED (only index 2 read).
#[test]
fn t4_only_width() {
    let out = refresh_toolbox_width(0.0, || Some(1), |_| (111.0, 222.0, 333.0, 444.0));
    assert_eq!(out, 333.0, "t4 width only");
}

// t5: zero presence -- nav Some(0) RUNS the bounds leg (the port
// presence class -- B358 I10; 0 is REAL).
#[test]
fn t5_zero_presence() {
    let log = state();
    let out = refresh_toolbox_width(0.0, || Some(0), {
        let l = log.clone();
        move |h: u64| {
            l.borrow_mut().push(format!("bounds({})", h));
            (1.0, 2.0, 77.0, 4.0)
        }
    });
    assert_eq!(out, 77.0, "t5 runs");
    let snap = log.borrow();
    assert_eq!(*snap, vec!["bounds(0)".to_string()], "t5 zero rides");
}

// t6: the OLD value is ignored on success (in/out: only the skip
// keeps it).
#[test]
fn t6_old_ignored_on_success() {
    let out = refresh_toolbox_width(50.0, || Some(9), |_| (1.0, 2.0, 60.0, 4.0));
    assert_eq!(out, 60.0, "t6 new width");
}

// P3.5: purity -- repeated calls give the same result.
#[test]
fn t7_purity() {
    let call = || refresh_toolbox_width(50.0, || Some(9), |_| (1.0, 2.0, 60.0, 4.0));
    assert_eq!(call(), 60.0, "t7 first");
    assert_eq!(call(), 60.0, "t7 second");
}
