// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

// NON-FLAT access (the B411 mod.rs note): the FLAT name
// `on_action_button_click` is OWNED by the B410 manager-side port —
// the item-side canonical path is the module path (the B401
// handle_event / B410 observe pattern).
use rewritten_rust::zen::live_folders::live_folder::on_action_button_click;

// Pins from probe b411_probe.js A1–A3 (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenLiveFolder.sys.mjs:112 — the queue row Q1833 (exact line, no
// ranges). The leading-`#` convention: NO `#` on this method (public
// — the manager-side dispatch seam calls it).

fn run(error_id: Option<&str>, log: &Rc<RefCell<Vec<String>>>) {
    let log_refresh = Rc::clone(log);
    on_action_button_click(error_id, move || {
        log_refresh.borrow_mut().push("refresh".to_owned());
    });
}

#[test]
fn unit_exact_case_dispatches() {
    // JS :114-116 — the case "zen-live-folder-failed-fetch" →
    // refresh() ×1 (A1 — the VERBATIM case string).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(Some("zen-live-folder-failed-fetch"), &log);
    assert_eq!(*log.borrow(), vec!["refresh".to_owned()]);
}

#[test]
fn edge_other_ids_silent() {
    // JS :113-118 — the switch has NO default: any other id silently
    // passes (A2 — "", "other", case-variants, trailing space).
    let log = Rc::new(RefCell::new(Vec::new()));
    for id in [
        "",
        "other",
        "Zen-Live-Folder-Failed-Fetch",
        "zen-live-folder-failed-fetch ",
        " zen-live-folder-failed-fetch",
        "zen-live-folder-failed-fetches",
    ] {
        run(Some(id), &log);
    }
    assert!(log.borrow().is_empty());
}

#[test]
fn edge_null_id_silent() {
    // JS switch(null)/switch(undefined) — the case matches NO nullish
    // value (A3 — 0 calls, no throw): the facts-in Option None leg.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(None, &log);
    assert!(log.borrow().is_empty());
}

#[test]
fn behavioral_case_sensitivity_verbatim() {
    // The case string is case-SENSITIVE (the JS `switch` ===
    // semantics — A2): only the exact spelling dispatches.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(Some("ZEN-LIVE-FOLDER-FAILED-FETCH"), &log);
    run(Some("Zen-live-folder-failed-fetch"), &log);
    assert!(log.borrow().is_empty());
    run(Some("zen-live-folder-failed-fetch"), &log);
    assert_eq!(log.borrow().len(), 1);
}

#[test]
fn unit_repeated_dispatches() {
    // The port is stateless — repeated exact calls dispatch each time
    // (the A1 count leg ×2).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(Some("zen-live-folder-failed-fetch"), &log);
    run(Some("zen-live-folder-failed-fetch"), &log);
    assert_eq!(
        *log.borrow(),
        vec!["refresh".to_owned(), "refresh".to_owned()]
    );
}

#[test]
fn unit_seam_call_counts_exactly_one() {
    // One gated call → the refresh seam fires EXACTLY once (the
    // `break` after the case — no fall-through, no double call).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(Some("zen-live-folder-failed-fetch"), &log);
    assert_eq!(log.borrow().len(), 1);
}

#[test]
fn security_ungated_legs_have_no_side_effects() {
    // The nullish/other legs perform NOTHING — no dispatch, no panic
    // (the A2/A3 count legs ×5).
    let log = Rc::new(RefCell::new(Vec::new()));
    for _ in 0..5 {
        run(None, &log);
        run(Some("nope"), &log);
    }
    assert!(log.borrow().is_empty());
}
