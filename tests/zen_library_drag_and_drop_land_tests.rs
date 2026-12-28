// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
#![forbid(unsafe_code)]
use rewritten_rust::zen::library::land;
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn pin_non_macosx_gate() {
    // Наблюдение: ZenLibraryDragAndDrop.mjs:216-218 + :206-208 — landingSupported false ->
    // ранний выход: beginTabLanding и _landDragImageOnElements не званы.
    let n = Rc::new(RefCell::new([0usize; 2]));
    let (n1, n2) = (Rc::clone(&n), Rc::clone(&n));
    land(
        "linux",
        false,
        "tab1",
        None,
        move |_| {
            n1.borrow_mut()[0] += 1;
            None
        },
        move |_, _| {
            n2.borrow_mut()[1] += 1;
        },
    );
    assert_eq!(*n.borrow(), [0, 0]);
}

#[test]
fn pin_macosx_reduce_motion_gate() {
    // Наблюдение: ZenLibraryDragAndDrop.mjs:207 — gReduceMotion закрывает врату на macosx
    // (platform === "macosx" && !gReduceMotion).
    let n = Rc::new(RefCell::new([0usize; 2]));
    let (n1, n2) = (Rc::clone(&n), Rc::clone(&n));
    land(
        "macosx",
        true,
        "tab1",
        None,
        move |_| {
            n1.borrow_mut()[0] += 1;
            None
        },
        move |_, _| {
            n2.borrow_mut()[1] += 1;
        },
    );
    assert_eq!(*n.borrow(), [0, 0]);
}

#[test]
fn pin_no_copy_no_land() {
    // Наблюдение: ZenLibraryDragAndDrop.mjs:219-220 — beginTabLanding не дал копии ->
    // _landDragImageOnElements не зван.
    let n = Rc::new(RefCell::new([0usize; 2]));
    let (n1, n2) = (Rc::clone(&n), Rc::clone(&n));
    land(
        "macosx",
        false,
        "tab1",
        None,
        move |_| {
            n1.borrow_mut()[0] += 1;
            None
        },
        move |_, _| {
            n2.borrow_mut()[1] += 1;
        },
    );
    assert_eq!(*n.borrow(), [1, 0]);
}

#[test]
fn pin_copy_lands_array_and_pair() {
    // Наблюдение: ZenLibraryDragAndDrop.mjs:221-224 — _landDragImageOnElements([copy],
    // new Map([[copy, placeBefore]])): массив из одной копии + пара (копия, placeBefore).
    let copies = Rc::new(RefCell::new(Vec::<String>::new()));
    let pair = Rc::new(RefCell::new(Vec::<(String, Option<String>)>::new()));
    let (c1, c2) = (Rc::clone(&copies), Rc::clone(&pair));
    land(
        "macosx",
        false,
        "tab1",
        Some("before-x".to_string()),
        |_| Some("copy1".to_string()),
        move |cs, ps| {
            *c1.borrow_mut() = cs;
            *c2.borrow_mut() = ps;
        },
    );
    assert_eq!(*copies.borrow(), vec!["copy1".to_string()]);
    assert_eq!(
        *pair.borrow(),
        vec![("copy1".to_string(), Some("before-x".to_string()))]
    );
}

#[test]
fn pin_place_before_null_in_pair() {
    // Наблюдение: ZenLibraryDragAndDrop.mjs:212 — placeBefore строка|null: нога None
    // сохраняется в паре (Map([[copy, null]])).
    let pair = Rc::new(RefCell::new(Vec::<(String, Option<String>)>::new()));
    let c = Rc::clone(&pair);
    land(
        "macosx",
        false,
        "tab2",
        None,
        |_| Some("copy2".to_string()),
        move |_, ps| {
            *c.borrow_mut() = ps;
        },
    );
    assert_eq!(*pair.borrow(), vec![("copy2".to_string(), None)]);
}
