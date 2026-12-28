// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
#![forbid(unsafe_code)]
use rewritten_rust::zen::library::place_indicator_in;
use rewritten_rust::zen::library::DropIndicatorPlacement;
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn pin_left_equals_inset() {
    // Наблюдение: ZenLibraryDragAndDrop.mjs:357,360 — inset = 14 VERBATIM; left = inset.
    let got = Rc::new(RefCell::new(None::<DropIndicatorPlacement>));
    let g = Rc::clone(&got);
    place_indicator_in("strip1", 0.0, 300.0, 0.0, move |p| {
        *g.borrow_mut() = Some(p);
    });
    let p = got.borrow().clone().expect("placement recorded");
    assert_eq!(p.left, 14.0);
}

#[test]
fn pin_width_formula() {
    // Наблюдение: ZenLibraryDragAndDrop.mjs:361 — width = strip.getBoundingClientRect().width
    // - 2 * inset: 300 - 28 = 272.
    let got = Rc::new(RefCell::new(None::<DropIndicatorPlacement>));
    let g = Rc::clone(&got);
    place_indicator_in("strip1", 0.0, 300.0, 0.0, move |p| {
        *g.borrow_mut() = Some(p);
    });
    let p = got.borrow().clone().expect("placement recorded");
    assert_eq!(p.width, 272.0);
}

#[test]
fn pin_top_formula() {
    // Наблюдение: ZenLibraryDragAndDrop.mjs:362 — top = offset + strip.scrollTop:
    // 50 + 100 = 150.
    let got = Rc::new(RefCell::new(None::<DropIndicatorPlacement>));
    let g = Rc::clone(&got);
    place_indicator_in("strip1", 50.0, 300.0, 100.0, move |p| {
        *g.borrow_mut() = Some(p);
    });
    let p = got.borrow().clone().expect("placement recorded");
    assert_eq!(p.top, 150.0);
}

#[test]
fn pin_parent_passthrough_and_negative_width() {
    // Наблюдение: ZenLibraryDragAndDrop.mjs:359,361 — parent = strip как есть;
    // rect.width < 2*inset -> отрицательная ширина проходит как есть (квирк записан).
    let got = Rc::new(RefCell::new(None::<DropIndicatorPlacement>));
    let g = Rc::clone(&got);
    place_indicator_in("strip9", 0.0, 20.0, 0.0, move |p| {
        *g.borrow_mut() = Some(p);
    });
    let p = got.borrow().clone().expect("placement recorded");
    assert_eq!(p.parent, "strip9");
    assert_eq!(p.width, -8.0);
}
