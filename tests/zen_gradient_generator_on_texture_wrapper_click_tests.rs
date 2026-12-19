// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#onTextureWrapperClick(event)` —
// `src/zen/spaces/ZenGradientGenerator.mjs:552` (Q2411 — size 7):
// the drag-suppression guard + the cycle(1) dispatch. Citation:
// ZenGradientGenerator.mjs:552 — the queue row Q2411 (own line,
// exact, no range). Pins from probe b335_probe.js 34/34 (Node
// host-language reimplementation; NOT original-code runs).
// IN-CLUSTER: the cycle leg is the same-batch Q2413 hub port.
use rewritten_rust::zen::spaces::gradient_generator::{
    on_texture_wrapper_click, TextureMovedState,
};
use std::cell::RefCell;

// CK1: the guard target===handler → the reset flip, the cycle
// leg NEVER fires.
#[test]
fn click_guard_target_resets() {
    let steps: RefCell<Vec<i64>> = RefCell::new(Vec::new());
    let next = on_texture_wrapper_click(
        TextureMovedState {
            texture_moved: true,
        },
        true,
        |s| steps.borrow_mut().push(s),
    );
    assert!(!next.texture_moved);
    assert!(steps.borrow().is_empty());
}

// CK2: the guard moved=true → the reset flip (idempotent shape),
// the cycle leg silent.
#[test]
fn click_guard_moved_resets() {
    let steps: RefCell<Vec<i64>> = RefCell::new(Vec::new());
    let next = on_texture_wrapper_click(
        TextureMovedState {
            texture_moved: true,
        },
        false,
        |s| steps.borrow_mut().push(s),
    );
    assert!(!next.texture_moved);
    assert!(steps.borrow().is_empty());
}

// CK3: both falsy → the VERBATIM step 1; the member UNTOUCHED.
#[test]
fn click_unguarded_cycles_verbatim() {
    let steps: RefCell<Vec<i64>> = RefCell::new(Vec::new());
    let next = on_texture_wrapper_click(
        TextureMovedState {
            texture_moved: false,
        },
        false,
        |s| steps.borrow_mut().push(s),
    );
    assert_eq!(steps.borrow().clone(), vec![1]);
    assert!(!next.texture_moved);
}

// CK4: moved=false + the guard → the write is value-wise the
// same (total flip), the cycle leg silent.
#[test]
fn click_guard_silent_reset() {
    let steps: RefCell<Vec<i64>> = RefCell::new(Vec::new());
    let next = on_texture_wrapper_click(
        TextureMovedState {
            texture_moved: false,
        },
        true,
        |s| steps.borrow_mut().push(s),
    );
    assert!(!next.texture_moved);
    assert!(steps.borrow().is_empty());
}

// CK5: the cycle leg fires EXACTLY ONCE (no double dispatch).
#[test]
fn click_cycle_once() {
    let steps: RefCell<Vec<i64>> = RefCell::new(Vec::new());
    on_texture_wrapper_click(
        TextureMovedState {
            texture_moved: false,
        },
        false,
        |s| steps.borrow_mut().push(s),
    );
    on_texture_wrapper_click(
        TextureMovedState {
            texture_moved: false,
        },
        false,
        |s| steps.borrow_mut().push(s),
    );
    assert_eq!(steps.borrow().clone(), vec![1, 1]);
}

// CK6: the guard has PRIORITY — target===handler AND moved=true
// both set → still the reset path (the || short-circuit shape).
#[test]
fn click_guard_priority() {
    let steps: RefCell<Vec<i64>> = RefCell::new(Vec::new());
    let next = on_texture_wrapper_click(
        TextureMovedState {
            texture_moved: true,
        },
        true,
        |s| steps.borrow_mut().push(s),
    );
    assert!(!next.texture_moved);
    assert!(steps.borrow().is_empty());
}

// CK7: the else path returns the INCOMING state unchanged
// (the pure-transition shape — the member untouched).
#[test]
fn click_unguarded_state_returned() {
    let next = on_texture_wrapper_click(
        TextureMovedState {
            texture_moved: false,
        },
        false,
        |_| {},
    );
    assert_eq!(
        next,
        TextureMovedState {
            texture_moved: false
        }
    );
}
