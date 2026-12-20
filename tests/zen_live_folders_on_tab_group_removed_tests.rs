// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::live_folders::on_tab_group_removed;

// Pins from probe b410_probe.js G1–G5 (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenLiveFoldersManager.sys.mjs:192 — the queue row Q1847 (exact
// line, no ranges). The leading-`#` private convention DROPPED
// (B171). The `false` second argument of the JS deleteFolder call
// rides HOST-RESOLVED at dispatch wiring (the delete_folder
// precedent — the call site passes `false` VERBATIM).

fn run(is_live: bool, id: &str, log: &Rc<RefCell<Vec<String>>>) {
    let log_dispatch = Rc::clone(log);
    on_tab_group_removed(is_live, id, |gid: &str| {
        log_dispatch.borrow_mut().push(format!("del:{gid}"));
    });
}

#[test]
fn unit_true_dispatches_with_id() {
    // JS :194-195 — the truthy gate passes → deleteFolder(id,
    // false) → the seam receives the id (G1).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(true, "tg-1", &log);
    assert_eq!(*log.borrow(), vec!["del:tg-1".to_string()]);
}

#[test]
fn unit_false_no_dispatch() {
    // The falsy gate → 0 calls (G2).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(false, "tg-1", &log);
    assert!(log.borrow().is_empty());
}

#[test]
fn edge_empty_id_verbatim() {
    // The empty id FORWARDS verbatim (G4 — the JS passes
    // tabGroup.id as-is; the gate does not inspect it).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(true, "", &log);
    assert_eq!(*log.borrow(), vec!["del:".to_string()]);
}

#[test]
fn unit_id_with_spaces_verbatim() {
    // Whitespace-laden ids ride VERBATIM (no trimming — G4 leg).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(true, " tab group ", &log);
    assert_eq!(*log.borrow(), vec!["del: tab group ".to_string()]);
}

#[test]
fn unit_dispatch_exactly_once() {
    // One gated call → exactly ONE dispatch (G5).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(true, "x", &log);
    assert_eq!(log.borrow().len(), 1);
}

#[test]
fn behavioral_gate_is_strict_bool() {
    // The facts-in contract: the JS truthy gate (probe G3 —
    // non-boolean truthy values dispatch) is host-extracted to
    // `bool`; the port gates on the extracted value — both legs
    // pinned.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(true, "a", &log);
    run(false, "b", &log);
    assert_eq!(*log.borrow(), vec!["del:a".to_string()]);
}

#[test]
fn purity_repeated_calls_identical() {
    // Two gated runs → two identical entries; the ungated run
    // stays silent (no carried state).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(true, "a", &log);
    run(false, "b", &log);
    run(true, "a", &log);
    assert_eq!(
        *log.borrow(),
        vec!["del:a".to_string(), "del:a".to_string()]
    );
}

#[test]
fn security_ungated_call_has_no_side_effects() {
    // The falsy leg performs NOTHING — no dispatch, no panic, no
    // output (G2 count leg).
    let log = Rc::new(RefCell::new(Vec::new()));
    for _ in 0..5 {
        run(false, "tg", &log);
    }
    assert!(log.borrow().is_empty());
}
