// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
#![forbid(unsafe_code)]
use rewritten_rust::zen::library::handle_dragover;
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn pin_no_item_seams_silent() {
    // Наблюдение: ZenLibraryDragAndDrop.mjs:99-102 — #draggedItem не дал элемента ->
    // ранний выход: ни один шов не зван.
    let n = Rc::new(RefCell::new(0usize));
    let (n1, n2, n3) = (Rc::clone(&n), Rc::clone(&n), Rc::clone(&n));
    handle_dragover(
        None,
        move || {
            *n1.borrow_mut() += 1;
        },
        move || {
            *n2.borrow_mut() += 1;
        },
        move |_| {
            *n3.borrow_mut() += 1;
        },
    );
    assert_eq!(*n.borrow(), 0);
}

#[test]
fn pin_item_sequence() {
    // Наблюдение: ZenLibraryDragAndDrop.mjs:103-108 — DOM-эффекты (:103-105 preventDefault/
    // stopPropagation/dropEffect="move") ЗАПИСАНЫ в коде, не фабрикованы; порядок швов:
    // #updateDragImageSpace -> _handle_tabDragOverToSplit -> #updateDropTarget.
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let (l1, l2, l3) = (Rc::clone(&log), Rc::clone(&log), Rc::clone(&log));
    handle_dragover(
        Some("tab1".to_string()),
        move || {
            l1.borrow_mut().push("updImg".to_string());
        },
        move || {
            l2.borrow_mut().push("toSplit".to_string());
        },
        move |item| {
            l3.borrow_mut().push(format!("updTarget:{}", item));
        },
    );
    assert_eq!(
        *log.borrow(),
        vec![
            "updImg".to_string(),
            "toSplit".to_string(),
            "updTarget:tab1".to_string()
        ]
    );
}

#[test]
fn pin_item_passed_to_update_drop_target() {
    // Наблюдение: ZenLibraryDragAndDrop.mjs:108 — #updateDropTarget(event, item) получает
    // dragged-элемент.
    let got = Rc::new(RefCell::new(String::new()));
    let g = Rc::clone(&got);
    handle_dragover(
        Some("split-label-9".to_string()),
        || {},
        || {},
        move |item| {
            *g.borrow_mut() = item.to_string();
        },
    );
    assert_eq!(*got.borrow(), "split-label-9");
}

#[test]
fn pin_seams_run_exactly_once() {
    // Наблюдение: ZenLibraryDragAndDrop.mjs:106-108 — каждый помощник зван ровно один раз
    // за dragover.
    let n = Rc::new(RefCell::new([0usize; 3]));
    let (n1, n2, n3) = (Rc::clone(&n), Rc::clone(&n), Rc::clone(&n));
    handle_dragover(
        Some("tab1".to_string()),
        move || {
            n1.borrow_mut()[0] += 1;
        },
        move || {
            n2.borrow_mut()[1] += 1;
        },
        move |_| {
            n3.borrow_mut()[2] += 1;
        },
    );
    assert_eq!(*n.borrow(), [1, 1, 1]);
}
