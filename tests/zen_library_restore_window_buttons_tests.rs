// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#restoreWindowButtons()` —
// `src/zen/library/ZenLibrary.mjs:437-453` (Q1356 — size 16):
// the adopted-buttons restore. Citation: ZenLibrary.mjs:437 —
// the queue row Q1356 (own line, exact, no range). Pins from
// probe b377_probe.js (38/38 — Node v24 host-language
// reimplementation). The struct is KEPT UNTOUCHED (B188) — the
// field original_buttons_next_sibling carries the state.
use rewritten_rust::zen::library::library_ops::restore_window_buttons;
use rewritten_rust::zen::library::zen_library::AdoptedButtons;
use rewritten_rust::zen::library::zen_library::ZenLibrary;
use std::cell::RefCell;

fn lib_with(is_next: Option<u64>, sibling: Option<u64>, clone: u64) -> ZenLibrary {
    let mut library = ZenLibrary::new();
    library.original_buttons_next_sibling = Some(AdoptedButtons {
        is_next: is_next,
        sibling: sibling,
        clone: clone,
    });
    library
}

// --- >= 7 tests ---------------------------------------------------------

#[test]
fn unit_guard_null_no_legs() {
    // R1: adopted null — the guard fires: NO legs; the field
    // stays null.
    let mut library = ZenLibrary::new();
    let fired = RefCell::new(0usize);
    {
        let fired = &fired;
        restore_window_buttons(
            &mut library,
            99,
            |_| *fired.borrow_mut() += 1,
            |_, _| *fired.borrow_mut() += 1,
            |_, _| *fired.borrow_mut() += 1,
        );
    }
    assert_eq!(*fired.borrow(), 0);
    assert!(library.original_buttons_next_sibling.is_none());
}

#[test]
fn unit_before_leg() {
    // R2: isNext node — remove_clone + insert_before + the
    // = null write.
    let mut library = lib_with(Some(1), Some(22), 11);
    let args: RefCell<Vec<(u64, u64)>> = RefCell::new(Vec::new());
    {
        let args = &args;
        restore_window_buttons(
            &mut library,
            99,
            |c| args.borrow_mut().push((0, c)),
            |s, r| args.borrow_mut().push((10 + s, r)),
            |s, r| args.borrow_mut().push((20 + s, r)),
        );
    }
    assert_eq!(*args.borrow(), vec![(0, 11), (32, 99)]);
    assert!(library.original_buttons_next_sibling.is_none());
}

#[test]
fn unit_after_leg() {
    // R3: isNext null — the falsy-node leg: insert_after.
    let mut library = lib_with(None, Some(22), 11);
    let args: RefCell<Vec<(u64, u64)>> = RefCell::new(Vec::new());
    {
        let args = &args;
        restore_window_buttons(
            &mut library,
            99,
            |_| {},
            |s, r| args.borrow_mut().push((10 + s, r)),
            |s, r| args.borrow_mut().push((20 + s, r)),
        );
    }
    assert_eq!(*args.borrow(), vec![(42, 99)]);
}

#[test]
fn unit_remove_before_insert() {
    // R4: order — remove_clone BEFORE insert (JS :444 → :445).
    let mut library = lib_with(Some(1), Some(2), 1);
    let order: RefCell<Vec<usize>> = RefCell::new(Vec::new());
    {
        let order = &order;
        restore_window_buttons(
            &mut library,
            9,
            |_| order.borrow_mut().push(1),
            |_, _| order.borrow_mut().push(2),
            |_, _| order.borrow_mut().push(2),
        );
    }
    assert_eq!(*order.borrow(), vec![1, 2]);
}

#[test]
fn unit_actual_rides() {
    // R5: actual_window_buttons rides VERBATIM (the FFI value).
    let mut library = lib_with(Some(1), Some(2), 1);
    let seen = RefCell::new(0u64);
    {
        let seen = &seen;
        restore_window_buttons(
            &mut library,
            424242,
            |_| {},
            |_, r| *seen.borrow_mut() = r,
            |_, _| {},
        );
    }
    assert_eq!(*seen.borrow(), 424242);
}

#[test]
fn unit_sibling_rides() {
    // R6: sibling rides VERBATIM (the before/after first arg).
    let mut library = lib_with(None, Some(777), 1);
    let seen = RefCell::new(0u64);
    {
        let seen = &seen;
        restore_window_buttons(
            &mut library,
            9,
            |_| {},
            |_, _| {},
            |s, _| *seen.borrow_mut() = s,
        );
    }
    assert_eq!(*seen.borrow(), 777);
}

#[test]
fn unit_clone_rides() {
    // R7: clone rides VERBATIM into remove_clone.
    let mut library = lib_with(None, Some(2), 555);
    let seen = RefCell::new(0u64);
    {
        let seen = &seen;
        restore_window_buttons(
            &mut library,
            9,
            |c| *seen.borrow_mut() = c,
            |_, _| {},
            |_, _| {},
        );
    }
    assert_eq!(*seen.borrow(), 555);
}

#[test]
fn unit_null_write_last() {
    // R8: the = null write fires EXACTLY ONCE and LAST.
    let mut library = lib_with(Some(1), Some(2), 1);
    let order: RefCell<Vec<usize>> = RefCell::new(Vec::new());
    {
        let order = &order;
        restore_window_buttons(
            &mut library,
            9,
            |_| {},
            |_, _| order.borrow_mut().push(1),
            |_, _| {},
        );
    }
    assert_eq!(*order.borrow(), vec![1]);
    assert!(library.original_buttons_next_sibling.is_none());
}

#[test]
fn unit_zero_node_handle_before() {
    // THE QUIRK mirror: the NODE domain — Some(0) is a node
    // handle (always JS-truthy) → BEFORE (the instance-handle
    // falsy-0 mirror of the B323 close does NOT apply here).
    let mut library = lib_with(Some(0), Some(2), 1);
    let leg = RefCell::new(0usize);
    {
        let leg = &leg;
        restore_window_buttons(
            &mut library,
            9,
            |_| {},
            |_, _| *leg.borrow_mut() += 1,
            |_, _| *leg.borrow_mut() += 10,
        );
    }
    assert_eq!(*leg.borrow(), 1);
}
