// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getMotion()` —
// `src/zen/welcome/ZenWelcome.mjs:69` (Q3137): the motion-object
// getter (ONE-expression delegation `return gZenUIManager.motion`
// — the ambient property read is the seam). Family import:
// parse_xul (Q3139 — the sibling thin delegation; the B128
// family-pair scheme). Pins from probe b137_probe.js P2/P4/P5/P6
// (Node v24 host-language reimplementation; NOT original-code
// runs). Citation: ZenWelcome.mjs:69 — the queue row Q3137
// (exact line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::welcome::{get_motion, parse_xul};

/// Run the port; the record lands in `log`.
fn run(log: &Rc<RefCell<Vec<String>>>) -> u64 {
    let log_rec = Rc::clone(log);
    get_motion(move || {
        log_rec.borrow_mut().push("readMotion".to_string());
        55 // motion handle (host-resolved)
    })
}

/// Independent reference (ZenWelcome.mjs:70): the delegation.
fn reference() -> (Vec<String>, u64) {
    (vec!["readMotion".to_string()], 55)
}

#[test]
fn unit_single_read() {
    // P2a: the getter reads EXACTLY once (ONE property access).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&log);
    assert_eq!(log.borrow().clone(), vec!["readMotion"]);
}

#[test]
fn unit_result_passthrough() {
    // P2b: the motion handle flows back UNCHANGED — the port never
    // fabricates (thin-getter precedent: B124 overflows + B128
    // workspace_uuid RAW-passthrough).
    let log = Rc::new(RefCell::new(Vec::new()));
    let result = run(&log);
    assert_eq!(result, 55);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The delegation against the independent reference (the port
    // is input-free — the chain is fixed).
    for i in 0..8 {
        let log = Rc::new(RefCell::new(Vec::new()));
        let result = run(&log);
        let (rec, rec_result) = reference();
        assert_eq!(log.borrow().clone(), rec, "i={i}");
        assert_eq!(result, rec_result, "i={i}");
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P4: 1000 calls — the identical record each time.
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(&log);
        assert_eq!(log.borrow().clone(), vec!["readMotion"], "i={i}");
    }
}

#[test]
fn security_ambient_property_is_host_chained() {
    // P2c: gZenUIManager.motion — the ambient property read is
    // the seam (host-chained): the port owns NO global state and
    // NEVER fabricates the handle (the value 55 is the host's).
    let log = Rc::new(RefCell::new(Vec::new()));
    let log_rec = Rc::clone(&log);
    let result = get_motion(move || {
        log_rec.borrow_mut().push("readMotion".to_string());
        u64::MAX
    });
    assert_eq!(result, u64::MAX);
    assert_eq!(log.borrow().clone(), vec!["readMotion"]);
}

#[test]
fn unit_handle_edge_values_pass_through() {
    // Edge: the handle extremes (0 and u64::MAX) flow back
    // UNCHANGED — the port never inspects, clamps or rewrites the
    // value (it is opaque data, not a number to reason about).
    for handle in [0_u64, u64::MAX] {
        let log = Rc::new(RefCell::new(Vec::new()));
        let log_rec = Rc::clone(&log);
        let result = get_motion(move || {
            log_rec.borrow_mut().push("readMotion".to_string());
            handle
        });
        assert_eq!(result, handle);
        assert_eq!(log.borrow().clone(), vec!["readMotion"]);
    }
}

#[test]
fn family_link_parse_xul_sibling() {
    // P6c: the sibling thin delegation — parse_xul (Q3139). Both
    // ports coexist; each delegates EXACTLY once with its own
    // ambient boundary (property-read vs FFI-call).
    let log = Rc::new(RefCell::new(Vec::new()));
    let result_motion = run(&log);
    let log_p = Rc::clone(&log);
    let result_xul = parse_xul("<html:div id=\"x\"/>".to_string(), move |xul| {
        log_p.borrow_mut().push(format!("parse:{xul}"));
        66 // fragment handle (host-resolved)
    });
    assert_eq!(result_motion, 55);
    assert_eq!(result_xul, 66);
    assert_eq!(
        log.borrow().clone(),
        vec![
            "readMotion".to_string(),
            "parse:<html:div id=\"x\"/>".to_string()
        ]
    );
}
