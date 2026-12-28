// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
#![forbid(unsafe_code)]
use rewritten_rust::zen::library::is_split_view_label;
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn pin_both_true_and_call_order() {
    // Наблюдение: ZenLibraryDragAndDrop.mjs:39-44 — gBrowser.isTabGroupLabel(item) &&
    // !!item.group?.hasAttribute("split-view-group"); предикат метки первым, затем attr.
    let calls = Rc::new(RefCell::new(Vec::<String>::new()));
    let c1 = Rc::clone(&calls);
    let c2 = Rc::clone(&calls);
    let r = is_split_view_label(
        "it",
        |_| {
            c1.borrow_mut().push("label".to_string());
            true
        },
        |_| {
            c2.borrow_mut().push("attr".to_string());
            true
        },
    );
    assert!(r);
    assert_eq!(
        *calls.borrow(),
        vec!["label".to_string(), "attr".to_string()]
    );
}

#[test]
fn pin_label_false_short_circuits() {
    // Наблюдение: ZenLibraryDragAndDrop.mjs:41 — && короткое замыкание: метка false -> attr не зван.
    let calls = Rc::new(RefCell::new(Vec::<String>::new()));
    let c = Rc::clone(&calls);
    let r = is_split_view_label(
        "it",
        |_| false,
        |_| {
            c.borrow_mut().push("attr".to_string());
            true
        },
    );
    assert!(!r);
    assert!(calls.borrow().is_empty());
}

#[test]
fn pin_attr_false() {
    // Наблюдение: ZenLibraryDragAndDrop.mjs:42 — group без split-view-group атрибута -> false.
    let r = is_split_view_label("it", |_| true, |_| false);
    assert!(!r);
}

#[test]
fn pin_both_false() {
    // Наблюдение: ZenLibraryDragAndDrop.mjs:41-42 — оба предиката false -> false.
    let r = is_split_view_label("it", |_| false, |_| false);
    assert!(!r);
}
