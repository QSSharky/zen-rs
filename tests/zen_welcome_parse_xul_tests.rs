// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `parseXUL(xul)` —
// `src/zen/welcome/ZenWelcome.mjs:77` (Q3139): the XUL parser
// wrapper (ONE-expression delegation
// `window.MozXULElement.parseXULToFragment(xul)` — the ambient
// FFI is the seam; the xul string is DATA forwarded VERBATIM).
// Family import: get_motion (Q3137 — the sibling thin delegation;
// the B128 family-pair scheme). Pins from probe b137_probe.js
// P3/P4/P5/P6 (Node v24 host-language reimplementation; NOT
// original-code runs). Citation: ZenWelcome.mjs:77 — the queue
// row Q3139 (exact line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::welcome::{get_motion, parse_xul};

/// Run the port; the record lands in `log`.
fn run(xul: String, log: &Rc<RefCell<Vec<String>>>) -> u64 {
    let log_rec = Rc::clone(log);
    parse_xul(xul, move |x| {
        log_rec.borrow_mut().push(format!("parse:{x}"));
        66 // fragment handle (host-resolved)
    })
}

/// Independent reference (ZenWelcome.mjs:78): the delegation.
fn reference(xul: &str) -> (Vec<String>, u64) {
    (vec![format!("parse:{xul}")], 66)
}

#[test]
fn unit_single_call_verbatim_forward() {
    // P3a: the xul string forwarded VERBATIM — EXACTLY one call.
    let log = Rc::new(RefCell::new(Vec::new()));
    run("<html:div id=\"x\"/>".to_string(), &log);
    assert_eq!(log.borrow().clone(), vec!["parse:<html:div id=\"x\"/>"]);
}

#[test]
fn unit_result_passthrough() {
    // P3b: the fragment handle flows back UNCHANGED — the port
    // never fabricates (the consumer at :103 feeds appendChild —
    // P6d, host-side).
    let log = Rc::new(RefCell::new(Vec::new()));
    let result = run("<html:div/>".to_string(), &log);
    assert_eq!(result, 66);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The xul-string matrix against the independent reference.
    for xul in [
        "",
        "<html:div/>",
        "<html:video id=\"zen-welcome-video\"/>",
        "<div>not xul-namespaced</div>",
    ] {
        let log = Rc::new(RefCell::new(Vec::new()));
        let result = run(xul.to_string(), &log);
        let (rec, rec_result) = reference(xul);
        assert_eq!(log.borrow().clone(), rec, "xul={xul}");
        assert_eq!(result, rec_result, "xul={xul}");
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P4: 1000 calls — the identical record each time.
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run("<html:div/>".to_string(), &log);
        assert_eq!(log.borrow().clone(), vec!["parse:<html:div/>"], "i={i}");
    }
}

#[test]
fn security_xul_is_data_never_interpreted() {
    // P3c/P5b: the xul string is DATA — forwarded, NOT interpreted
    // in-port (no tag parsing, no attribute scanning); the port
    // cannot be injected into even if the caller passes markup.
    let evil = "<script>bad()</script>";
    let log = Rc::new(RefCell::new(Vec::new()));
    run(evil.to_string(), &log);
    assert_eq!(log.borrow().clone(), vec![format!("parse:{evil}")]);
    // The empty string is a valid data value (no guard in the
    // original — one call regardless).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(String::new(), &log);
    assert_eq!(log.borrow().clone(), vec!["parse:"]);
}

#[test]
fn unit_format_braces_forwarded_verbatim() {
    // Edge: format!-hostile content (braces, percent) forwarded
    // VERBATIM — the port owns no string formatting of the xul
    // data (the seam receives it byte-for-byte).
    let xul = "<div title=\"{} {:?} %s 100%\"/>";
    let log = Rc::new(RefCell::new(Vec::new()));
    run(xul.to_string(), &log);
    assert_eq!(log.borrow().clone(), vec![format!("parse:{xul}")]);
}

#[test]
fn family_link_get_motion_sibling() {
    // P6c: the sibling thin delegation — get_motion (Q3137). Both
    // ports coexist; each delegates EXACTLY once with its own
    // ambient boundary (FFI-call vs property-read).
    let log = Rc::new(RefCell::new(Vec::new()));
    let log_m = Rc::clone(&log);
    let result_motion = get_motion(move || {
        log_m.borrow_mut().push("readMotion".to_string());
        55
    });
    let result_xul = run("<html:div/>".to_string(), &log);
    assert_eq!(result_motion, 55);
    assert_eq!(result_xul, 66);
    assert_eq!(
        log.borrow().clone(),
        vec!["readMotion".to_string(), "parse:<html:div/>".to_string()]
    );
}
