// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#onTextureHandlerMouseDown(event)` —
// `src/zen/spaces/ZenGradientGenerator.mjs:593` (Q2414 — size 8):
// the drag-flag reset + the preventDefault leg + the TWO VERBATIM
// document-listener registrations. Citation: ZenGradientGenerator.mjs:593 —
// the queue row Q2414 (own line, exact, no range). Pins from probe
// b336_probe.js 30/30 (Node host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::spaces::gradient_generator::{
    on_texture_handler_mouse_down, TextureMovedState,
};
use std::cell::RefCell;

// MD1: the moved=true input — the write answers false (witnessed).
#[test]
fn down_resets_moved() {
    let next = on_texture_handler_mouse_down(
        TextureMovedState {
            texture_moved: true,
        },
        || {},
        |_| {},
    );
    assert!(!next.texture_moved);
}

// MD2: the leg order — prevent FIRST, then mousemove, then mouseup.
#[test]
fn down_leg_order() {
    let seq: RefCell<Vec<String>> = RefCell::new(Vec::new());
    on_texture_handler_mouse_down(
        TextureMovedState {
            texture_moved: true,
        },
        || seq.borrow_mut().push("p".to_string()),
        |e| seq.borrow_mut().push(e.to_string()),
    );
    assert_eq!(
        seq.borrow().clone(),
        vec![
            "p".to_string(),
            "mousemove".to_string(),
            "mouseup".to_string()
        ]
    );
}

// MD3: the event literals VERBATIM — exactly two adds.
#[test]
fn down_literals_verbatim() {
    let evs: RefCell<Vec<String>> = RefCell::new(Vec::new());
    on_texture_handler_mouse_down(
        TextureMovedState {
            texture_moved: false,
        },
        || {},
        |e| evs.borrow_mut().push(e.to_string()),
    );
    assert_eq!(
        evs.borrow().clone(),
        vec!["mousemove".to_string(), "mouseup".to_string()]
    );
}

// MD4: the moved=false input — still false (the idempotent shape).
#[test]
fn down_idempotent_shape() {
    let next = on_texture_handler_mouse_down(
        TextureMovedState {
            texture_moved: false,
        },
        || {},
        |_| {},
    );
    assert!(!next.texture_moved);
}

// MD5: preventDefault fires EXACTLY once.
#[test]
fn down_prevent_once() {
    let n = RefCell::new(0u32);
    on_texture_handler_mouse_down(
        TextureMovedState {
            texture_moved: true,
        },
        || *n.borrow_mut() += 1,
        |_| {},
    );
    assert_eq!(*n.borrow(), 1);
}

// MD6: no extra legs — the total is 3.
#[test]
fn down_total_three_legs() {
    let n = RefCell::new(0u32);
    on_texture_handler_mouse_down(
        TextureMovedState {
            texture_moved: true,
        },
        || *n.borrow_mut() += 1,
        |_| *n.borrow_mut() += 1,
    );
    assert_eq!(*n.borrow(), 3);
}

// MD7: the repeat call — the sequence repeats (the shape stability).
#[test]
fn down_repeat_stable() {
    let seq: RefCell<Vec<String>> = RefCell::new(Vec::new());
    on_texture_handler_mouse_down(
        TextureMovedState {
            texture_moved: false,
        },
        || seq.borrow_mut().push("p".to_string()),
        |e| seq.borrow_mut().push(e.to_string()),
    );
    let next = on_texture_handler_mouse_down(
        TextureMovedState {
            texture_moved: false,
        },
        || seq.borrow_mut().push("p".to_string()),
        |e| seq.borrow_mut().push(e.to_string()),
    );
    assert!(!next.texture_moved);
    assert_eq!(
        seq.borrow().clone(),
        vec![
            "p".to_string(),
            "mousemove".to_string(),
            "mouseup".to_string(),
            "p".to_string(),
            "mousemove".to_string(),
            "mouseup".to_string()
        ]
    );
}
