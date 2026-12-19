// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `clearSpaceSwitchTimer()` —
// `src/zen/drag-and-drop/ZenDragAndDrop.js:737-742` (Q1042 — size 6):
// the timer-state reset. Citation: ZenDragAndDrop.js:737 — the queue
// row Q1042 (own line, exact, no range). QUIRK: the JS truthiness —
// the timer id 0 is FALSY (the B320 DA4 precedent; probe T3). Pins
// from probe b324_probe.js (74/74 — Node v24 host-language
// reimplementation).
use rewritten_rust::zen::drag_and_drop::zen_drag_and_drop::clear_space_switch_timer;
use std::cell::RefCell;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_none_no_call() {
    // T1: the null timer — no clear call, state stays None.
    let mut timer = None;
    let calls = RefCell::new(0usize);
    clear_space_switch_timer(&mut timer, |_| *calls.borrow_mut() += 1);
    assert_eq!(*calls.borrow(), 0);
    assert!(timer.is_none());
}

#[test]
fn unit_some_fires_and_resets() {
    // T2: Some(5) — the clear fires with the EXACT id, state resets.
    let mut timer = Some(5u64);
    let ids = RefCell::new(Vec::new());
    clear_space_switch_timer(&mut timer, |id| ids.borrow_mut().push(id));
    assert_eq!(*ids.borrow(), vec![5u64]);
    assert!(timer.is_none());
}

#[test]
fn unit_falsy_zero_quirk() {
    // T3: QUIRK — the id 0 is FALSY: NO clear call, NO reset (stays 0).
    let mut timer = Some(0u64);
    let calls = RefCell::new(0usize);
    clear_space_switch_timer(&mut timer, |_| *calls.borrow_mut() += 1);
    assert_eq!(*calls.borrow(), 0);
    assert_eq!(timer, Some(0u64));
}

#[test]
fn unit_falsy_zero_repeat() {
    // T7: the falsy-0 domain — repeated calls stay no-ops.
    let mut timer = Some(0u64);
    let calls = RefCell::new(0usize);
    for _ in 0..2 {
        clear_space_switch_timer(&mut timer, |_| *calls.borrow_mut() += 1);
    }
    assert_eq!(*calls.borrow(), 0);
    assert_eq!(timer, Some(0u64));
}

#[test]
fn unit_repeat_after_clear() {
    // T4: a second call after the clear — no second fire.
    let mut timer = Some(7u64);
    let calls = RefCell::new(0usize);
    clear_space_switch_timer(&mut timer, |_| *calls.borrow_mut() += 1);
    clear_space_switch_timer(&mut timer, |_| *calls.borrow_mut() += 1);
    assert_eq!(*calls.borrow(), 1);
    assert!(timer.is_none());
}

#[test]
fn unit_none_domain_repeat() {
    // T6: the null domain — repeated calls stay no-ops.
    let mut timer = None;
    let calls = RefCell::new(0usize);
    for _ in 0..2 {
        clear_space_switch_timer(&mut timer, |_| *calls.borrow_mut() += 1);
    }
    assert_eq!(*calls.borrow(), 0);
    assert!(timer.is_none());
}

#[test]
fn unit_large_id_domain() {
    // T-chain: the large-id domain fires and resets (the u64 carrier).
    let mut timer = Some(u64::MAX);
    let ids = RefCell::new(Vec::new());
    clear_space_switch_timer(&mut timer, |id| ids.borrow_mut().push(id));
    assert_eq!(*ids.borrow(), vec![u64::MAX]);
    assert!(timer.is_none());
}

#[test]
fn unit_id_one_fires() {
    // T-chain: the id 1 (the smallest positive) fires (not falsy).
    let mut timer = Some(1u64);
    let calls = RefCell::new(0usize);
    clear_space_switch_timer(&mut timer, |_| *calls.borrow_mut() += 1);
    assert_eq!(*calls.borrow(), 1);
    assert!(timer.is_none());
}
