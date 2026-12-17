// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get textContainer()` —
// `src/zen/welcome/ZenWelcome.mjs:246` (Q3147): the sidebar-content
// container getter (document.getElementById wrapper — the VERBATIM
// id "zen-welcome-page-sidebar-content"). Family import: the three
// sibling getters (the B128 family-pair scheme — confusion pins).
// Pins from probe b136_probe.js P1/P5/P6/P7/P8 (Node v24
// host-language reimplementation; NOT original-code runs).
// Citation: ZenWelcome.mjs:246 — the queue row Q3147 (exact line,
// no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::welcome::{
    back_button, buttons_container, content_container, text_container,
};

/// Run the port; the record lands in `log`.
fn run(log: &Rc<RefCell<Vec<String>>>) -> u64 {
    let log_rec = Rc::clone(log);
    text_container(move |id| {
        log_rec.borrow_mut().push(id.to_string());
        42 // element handle (host-resolved)
    })
}

/// Independent reference (ZenWelcome.mjs:247): the delegation.
fn reference() -> (Vec<String>, u64) {
    (vec!["zen-welcome-page-sidebar-content".to_string()], 42)
}

#[test]
fn unit_literal_verbatim() {
    // P1a: the VERBATIM id — the seam receives EXACTLY it.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&log);
    assert_eq!(
        log.borrow().clone(),
        vec!["zen-welcome-page-sidebar-content"]
    );
}

#[test]
fn unit_single_call() {
    // The getter delegates EXACTLY once (ONE getElementById call).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&log);
    assert_eq!(log.borrow().len(), 1);
}

#[test]
fn unit_result_passthrough() {
    // P7b: the element handle flows back UNCHANGED (the port never
    // fabricates — P8b thin-wrapper precedent).
    let log = Rc::new(RefCell::new(Vec::new()));
    let result = run(&log);
    assert_eq!(result, 42);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The delegation against the independent reference.
    for i in 0..8 {
        let log = Rc::new(RefCell::new(Vec::new()));
        let result = run(&log);
        let (rec_ids, rec_result) = reference();
        assert_eq!(log.borrow().clone(), rec_ids, "i={i}");
        assert_eq!(result, rec_result, "i={i}");
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P6: 1000 calls — the identical record each time.
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(&log);
        assert_eq!(
            log.borrow().clone(),
            vec!["zen-welcome-page-sidebar-content"],
            "i={i}"
        );
    }
}

#[test]
fn security_ids_are_fixed_literals() {
    // P7a: the id is a FIXED literal — never user data; the port
    // owns it (B115/B118/B119 precedent).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&log);
    let id = log.borrow()[0].clone();
    assert!(id.starts_with("zen-welcome-"));
    assert!(id.ends_with("-content"));
    assert!(id.contains("sidebar")); // P5b QUIRK: the "sidebar" prefix PRESENT
}

#[test]
fn family_confusion_pins() {
    // P5d: the near-identical ids are DISTINCT — each getter owns
    // EXACTLY its own id (the sidebar QUIRK varies per getter,
    // P5b). Cross-family import: all four ports coexist.
    let ids: Vec<String> = Vec::new();
    let ids = {
        let mut v = ids;
        let log = Rc::new(RefCell::new(Vec::new()));
        let l = Rc::clone(&log);
        text_container(move |id| {
            l.borrow_mut().push(id.to_string());
            42
        });
        v.push(format!("text:{}", log.borrow()[0]));
        log.borrow_mut().clear();
        let l = Rc::clone(&log);
        content_container(move |id| {
            l.borrow_mut().push(id.to_string());
            42
        });
        v.push(format!("content:{}", log.borrow()[0]));
        log.borrow_mut().clear();
        let l = Rc::clone(&log);
        buttons_container(move |id| {
            l.borrow_mut().push(id.to_string());
            42
        });
        v.push(format!("buttons:{}", log.borrow()[0]));
        log.borrow_mut().clear();
        let l = Rc::clone(&log);
        back_button(move |id| {
            l.borrow_mut().push(id.to_string());
            42
        });
        v.push(format!("back:{}", log.borrow()[0]));
        v
    };
    assert_eq!(
        ids,
        vec![
            "text:zen-welcome-page-sidebar-content",
            "content:zen-welcome-page-content",
            "buttons:zen-welcome-page-sidebar-buttons",
            "back:zen-welcome-back",
        ]
    );
}
