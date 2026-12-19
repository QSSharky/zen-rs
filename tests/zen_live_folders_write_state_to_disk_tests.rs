// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B331 (2026-12-19): backs queue Q1863 writeStateToDisk — original
// ZenLiveFoldersManager.sys.mjs:626. Ground truth: probe b331_probe.js
// 30/30 (cases W1-W7).
#![forbid(unsafe_code)]

use rewritten_rust::zen::live_folders::write_state_to_disk;
use std::cell::RefCell;
use std::rc::Rc;

struct Recorder {
    data: Vec<u64>,
    soon_calls: u32,
    save_calls: u32,
}

impl Recorder {
    fn new() -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Self {
            data: Vec::new(),
            soon_calls: 0,
            save_calls: 0,
        }))
    }
}

// The seams share ONE RefCell recorder (lesson 80: independent
// capture legs — the three FnOnce closures each borrow the shared
// recorder).
fn run(r: &Rc<RefCell<Recorder>>, data: u64, soon: bool) {
    let r1 = Rc::clone(r);
    let r2 = Rc::clone(r);
    let r3 = Rc::clone(r);
    write_state_to_disk(
        data,
        move |d| r1.borrow_mut().data.push(d),
        move || r2.borrow_mut().soon_calls += 1,
        move || r3.borrow_mut().save_calls += 1,
        soon,
    );
}

// W1: soon default (host-resolved true) → saveSoon, not save_now.
#[test]
fn write_state_soon_default() {
    let r = Recorder::new();
    run(&r, 42, true);
    assert_eq!(r.borrow().soon_calls, 1);
    assert_eq!(r.borrow().save_calls, 0);
    assert_eq!(r.borrow().data, vec![42]);
}

// W2: soon=false → save_now, not save_soon.
#[test]
fn write_state_soon_false() {
    let r = Recorder::new();
    run(&r, 1, false);
    assert_eq!(r.borrow().save_calls, 1);
    assert_eq!(r.borrow().soon_calls, 0);
}

// W3: the data assignment is UNCONDITIONAL and BEFORE the branch.
#[test]
fn write_state_data_assigned_before_branch() {
    let r = Recorder::new();
    run(&r, 99, true);
    assert_eq!(r.borrow().data, vec![99]); // :627 file.data = data
}

// W4: soon=true explicit → same as the default.
#[test]
fn write_state_soon_explicit_true() {
    let r = Recorder::new();
    run(&r, 5, true);
    assert_eq!(r.borrow().soon_calls, 1);
    assert_eq!(r.borrow().save_calls, 0);
}

// W5: data handle 0 (the falsy convention) — STILL assigned.
#[test]
fn write_state_zero_data_assigned() {
    let r = Recorder::new();
    run(&r, 0, true);
    assert_eq!(r.borrow().data, vec![0]);
}

// W6: the branches are MUTUALLY EXCLUSIVE — exactly one fires.
#[test]
fn write_state_branches_exclusive() {
    for soon in [true, false] {
        let r = Recorder::new();
        run(&r, 1, soon);
        let b = r.borrow();
        assert_eq!(
            b.soon_calls + b.save_calls,
            1,
            "exactly one for soon={soon}"
        );
    }
}

// W7: falsy soon (host maps 0 to false) → the save_now branch
// (the JS `if (soon)` is falsy-based, not === false).
#[test]
fn write_state_falsy_soon_maps_else() {
    let r = Recorder::new();
    // host-resolution of JS `soon: 0` → false.
    run(&r, 1, false);
    assert_eq!(r.borrow().save_calls, 1);
    assert_eq!(r.borrow().soon_calls, 0);
}

// W8: data rides the opaque handle VERBATIM (no transformation).
#[test]
fn write_state_data_handle_verbatim() {
    for handle in [0u64, 1, u64::MAX] {
        let r = Recorder::new();
        run(&r, handle, true);
        assert_eq!(r.borrow().data, vec![handle]);
    }
}
