// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#copyFile(download)` —
// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:452`
// (Q1567 — size 16): the guard + the five-leg XPCOM
// transferable chain. Citation: ZenLibraryDownloadsSection.mjs:452
// — the queue row Q1567 (own line, exact, no range). Pins from
// probe b334_probe.js 50/50 (Node v24 host-language
// reimplementation; NOT original-code runs). IN-CLUSTER: the
// doAction (Q1572) case "copy" dispatches here.
use rewritten_rust::zen::library::sections::downloads::{copy_file, CopyFileSeams, FILE_MIME};
use std::cell::RefCell;
use std::rc::Rc;

const CID: &str = "@mozilla.org/widget/transferable;1";

// The recorder shared by ALL legs (the B333 Rc/RefCell lesson).
fn seams_of(order: Rc<RefCell<Vec<String>>>, guard: bool) -> CopyFileSeams {
    let has_file_leg = {
        let o = Rc::clone(&order);
        Box::new(move |d: u64| {
            o.borrow_mut().push(format!("hasFile:{d}"));
            guard
        })
    };
    let create_leg = {
        let o = Rc::clone(&order);
        Box::new(move |cid: &str| {
            o.borrow_mut().push(format!("create:{cid}"));
            11u64 // the fixed transferable handle
        })
    };
    let init_leg = {
        let o = Rc::clone(&order);
        Box::new(move |t: u64, lc: u64| o.borrow_mut().push(format!("init:{t}:{lc}")))
    };
    let flavor_leg = {
        let o = Rc::clone(&order);
        Box::new(move |t: u64, m: &str| o.borrow_mut().push(format!("flavor:{t}:{m}")))
    };
    let file_leg = {
        let o = Rc::clone(&order);
        Box::new(move |d: u64| {
            o.borrow_mut().push(format!("file:{d}"));
            22u64 // the fixed file handle
        })
    };
    let set_leg = {
        let o = Rc::clone(&order);
        Box::new(move |t: u64, m: &str, f: u64| o.borrow_mut().push(format!("set:{t}:{m}:{f}")))
    };
    let clip_leg = {
        let o = Rc::clone(&order);
        Box::new(move |t: u64| o.borrow_mut().push(format!("clip:{t}")))
    };
    CopyFileSeams {
        has_file: has_file_leg,
        create_transferable: create_leg,
        init_transferable: init_leg,
        add_data_flavor: flavor_leg,
        file: file_leg,
        set_transfer_data: set_leg,
        set_clipboard_data: clip_leg,
    }
}

fn run(order: Rc<RefCell<Vec<String>>>, guard: bool) {
    copy_file(5, 6, seams_of(Rc::clone(&order), guard));
}

// CF1: the guard FALSE — the guard leg ONLY (the five chain legs
// stay silent).
#[test]
fn copy_guard_false_chain_silent() {
    let order: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    run(Rc::clone(&order), false);
    assert_eq!(order.borrow().clone(), vec!["hasFile:5".to_string()]);
}

// CF2: the full chain — the leg ORDER + the VERBATIM CID/MIME +
// the threaded handles.
#[test]
fn copy_full_chain_order() {
    let order: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    run(Rc::clone(&order), true);
    assert_eq!(
        order.borrow().clone(),
        vec![
            "hasFile:5".to_string(),
            format!("create:{CID}"),
            "init:11:6".to_string(),
            format!("flavor:11:{FILE_MIME}"),
            "file:5".to_string(),
            format!("set:11:{FILE_MIME}:22"),
            "clip:11".to_string(),
        ]
    );
}

// CF3: the contract id VERBATIM (semicolon + trailing 1) — the
// fetch_font_list B209 precedent.
#[test]
fn copy_cid_verbatim() {
    let order: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    run(Rc::clone(&order), true);
    assert_eq!(order.borrow()[1], format!("create:{CID}"));
}

// CF4: FILE_MIME rides BOTH legs (flavor + set) VERBATIM.
#[test]
fn copy_mime_rides_two_legs() {
    let order: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    run(Rc::clone(&order), true);
    let b = order.borrow();
    let mime_legs = b.iter().filter(|s| s.contains(FILE_MIME)).count();
    assert_eq!(mime_legs, 2);
    assert!(b.iter().any(|s| s.starts_with("flavor:11:")));
    assert!(b.iter().any(|s| s.starts_with("set:11:")));
}

// CF5: the file leg evaluates BEFORE the set leg (the JS
// left-to-right argument order — the show_in_folder B240
// convention).
#[test]
fn copy_file_leg_before_set_leg() {
    let order: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    run(Rc::clone(&order), true);
    let b = order.borrow();
    let i_file = b
        .iter()
        .position(|s| s.starts_with("file:"))
        .expect("file leg");
    let i_set = b
        .iter()
        .position(|s| s.starts_with("set:"))
        .expect("set leg");
    assert!(i_file < i_set);
}

// CF6: the transferable handle threads through every chain leg
// after the create (the file leg is the argument evaluation —
// the handle does not touch it).
#[test]
fn copy_handle_threads() {
    let order: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    run(Rc::clone(&order), true);
    let b = order.borrow();
    for entry in b.iter().skip(2) {
        if entry.starts_with("file:") {
            continue; // the argument evaluation — no handle
        }
        assert!(entry.contains(":11"), "leg {entry:?} must carry the handle");
    }
}

// CF7: the load context rides the init leg (the
// window.docShell.QueryInterface chain is host-resolved).
#[test]
fn copy_load_context_rides_init() {
    let order: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    copy_file(5, 42, seams_of(Rc::clone(&order), true));
    assert_eq!(order.borrow()[2], "init:11:42".to_string());
}
