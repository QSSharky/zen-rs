// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
#![forbid(unsafe_code)]
use rewritten_rust::zen::library::handle_dragleave;
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn pin_contains_true_no_clear() {
    // Наблюдение: ZenLibraryDragAndDrop.mjs:129-131 — relatedTarget внутри currentTarget ->
    // clearDragOverVisuals НЕ зван.
    let n = Rc::new(RefCell::new(0usize));
    let c = Rc::clone(&n);
    handle_dragleave(
        || true,
        move || {
            *c.borrow_mut() += 1;
        },
    );
    assert_eq!(*n.borrow(), 0);
}

#[test]
fn pin_contains_false_clears() {
    // Наблюдение: ZenLibraryDragAndDrop.mjs:129-131 — !contains -> clearDragOverVisuals().
    let n = Rc::new(RefCell::new(0usize));
    let c = Rc::clone(&n);
    handle_dragleave(
        || false,
        move || {
            *c.borrow_mut() += 1;
        },
    );
    assert_eq!(*n.borrow(), 1);
}

#[test]
fn pin_contains_seam_called_once() {
    // Наблюдение: ZenLibraryDragAndDrop.mjs:129 — contains-предикат вычисляется ровно один раз.
    let n = Rc::new(RefCell::new(0usize));
    let c = Rc::clone(&n);
    handle_dragleave(
        move || {
            *c.borrow_mut() += 1;
            false
        },
        || {},
    );
    assert_eq!(*n.borrow(), 1);
}
