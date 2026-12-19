// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#doAction(action, download)` —
// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:526`
// (Q1572 — size 31): the nine-case action executor (NO default
// arm). Citation: ZenLibraryDownloadsSection.mjs:526 — the queue
// row Q1572 (own line, exact, no range). Pins from probe
// b334_probe.js 50/50 (Node v24 host-language reimplementation;
// NOT original-code runs). IN-CLUSTER: the case "copy" leg is the
// same-batch Q1567 copyFile port (the cluster edge :531-533).
use rewritten_rust::zen::library::sections::downloads::{do_action, DoActionSeams};
use std::cell::RefCell;
use std::rc::Rc;

// The recorder shared by ALL legs (the B333 Rc/RefCell lesson —
// each boxed closure owns an Rc clone; the legs witness
// independently).
fn seams_of(order: Rc<RefCell<Vec<String>>>) -> DoActionSeams {
    fn leg(order: &Rc<RefCell<Vec<String>>>, tag: &'static str) -> Box<dyn FnOnce(u64)> {
        let o = Rc::clone(order);
        Box::new(move |d: u64| o.borrow_mut().push(format!("{tag}:{d}")))
    }
    let o = Rc::clone(&order);
    let cancel_leg = {
        let o = Rc::clone(&order);
        Box::new(move |d: u64| {
            o.borrow_mut().push(format!("cancel:{d}"));
            101u64 // the fixed handle (the probe H1 twin)
        })
    };
    let start_leg = {
        let o = Rc::clone(&order);
        Box::new(move |d: u64| {
            o.borrow_mut().push(format!("start:{d}"));
            202u64 // the fixed handle (the probe H2 twin)
        })
    };
    let catch_leg = {
        let o = Rc::clone(&order);
        Box::new(move |h: u64| o.borrow_mut().push(format!("catch:{h}")))
    };
    let unblock_leg = {
        let o = Rc::clone(&order);
        Box::new(move |d: u64, w: u64| o.borrow_mut().push(format!("unblock:{d}:{w}")))
    };
    DoActionSeams {
        open_download: leg(&o, "open"),
        copy_file: leg(&Rc::clone(&order), "copy"),
        copy_download_link: leg(&Rc::clone(&order), "copy-link"),
        show_in_folder: leg(&Rc::clone(&order), "show"),
        cancel: cancel_leg,
        catch_console: catch_leg,
        start: start_leg,
        confirm_unblock: unblock_leg,
        hide_download: leg(&Rc::clone(&order), "hide"),
        delete_download_file: leg(&Rc::clone(&order), "delete"),
    }
}

// DA1: "open" — ONE leg, the in-family openDownload (Q1566).
#[test]
fn action_open_single_leg() {
    let order: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    do_action("open", 88, 99, seams_of(Rc::clone(&order)));
    assert_eq!(order.borrow().clone(), vec!["open:88".to_string()]);
}

// DA2: "copy" — the IN-CLUSTER leg (the Q1567 sibling).
#[test]
fn action_copy_in_cluster_leg() {
    let order: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    do_action("copy", 88, 99, seams_of(Rc::clone(&order)));
    assert_eq!(order.borrow().clone(), vec!["copy:88".to_string()]);
}

// DA3: "copy-link" — the FFI delegate leg.
#[test]
fn action_copy_link_leg() {
    let order: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    do_action("copy-link", 88, 99, seams_of(Rc::clone(&order)));
    assert_eq!(order.borrow().clone(), vec!["copy-link:88".to_string()]);
}

// DA4: "show" — the in-family showInFolder (Q1561) leg.
#[test]
fn action_show_leg() {
    let order: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    do_action("show", 88, 99, seams_of(Rc::clone(&order)));
    assert_eq!(order.borrow().clone(), vec!["show:88".to_string()]);
}

// DA5: "pause" — the cancel leg THEN the shared catch attach
// (the B239 chain modeling; the handle threads into the attach).
#[test]
fn action_pause_chain_order() {
    let order: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    do_action("pause", 88, 99, seams_of(Rc::clone(&order)));
    assert_eq!(
        order.borrow().clone(),
        vec!["cancel:88".to_string(), "catch:101".to_string()]
    );
}

// DA6: "resume" — the start leg THEN the shared catch attach.
#[test]
fn action_resume_chain_order() {
    let order: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    do_action("resume", 88, 99, seams_of(Rc::clone(&order)));
    assert_eq!(
        order.borrow().clone(),
        vec!["start:88".to_string(), "catch:202".to_string()]
    );
}

// DA7: "unblock" — the download + window handles ride (the bound
// openDownload third argument is host-side wired — documented).
#[test]
fn action_unblock_handles() {
    let order: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    do_action("unblock", 88, 99, seams_of(Rc::clone(&order)));
    assert_eq!(order.borrow().clone(), vec!["unblock:88:99".to_string()]);
}

// DA8: "hide" — the in-family hideDownload (Q1568) leg.
#[test]
fn action_hide_leg() {
    let order: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    do_action("hide", 88, 99, seams_of(Rc::clone(&order)));
    assert_eq!(order.borrow().clone(), vec!["hide:88".to_string()]);
}

// DA9: "delete" — the in-family deleteDownloadFile (Q1569) leg.
#[test]
fn action_delete_leg() {
    let order: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    do_action("delete", 88, 99, seams_of(Rc::clone(&order)));
    assert_eq!(order.borrow().clone(), vec!["delete:88".to_string()]);
}

// DA10: the unknown/empty action — ZERO legs (NO default arm).
#[test]
fn action_unknown_silent() {
    for action in ["", "nope", "OPEN"] {
        let order: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
        do_action(action, 88, 99, seams_of(Rc::clone(&order)));
        assert!(
            order.borrow().is_empty(),
            "action {action:?} must be silent"
        );
    }
}

// DA11: the shared catch attach fires EXACTLY ONCE per call (the
// branches are exclusive — no double attach).
#[test]
fn action_catch_attach_once() {
    let order: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    do_action("pause", 88, 99, seams_of(Rc::clone(&order)));
    let catches = order
        .borrow()
        .iter()
        .filter(|s| s.starts_with("catch:"))
        .count();
    assert_eq!(catches, 1);
}
