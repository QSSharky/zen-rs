// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

// Clean-room port of the `version.addEventListener("keydown", ...)` call site
// (Q0401). Original `src/zen/about/zen-about.js:104-109`: register a keydown
// listener whose handler checks `event.key == "Enter" || event.key == " "`
// (:105) then preventDefault() (:106) + copyBuildInfo() (:107). No DOM in the
// carrier: the event is a token (String = the key payload here), key extraction
// and the two actions are seams; registration appends a VersionKeyListener.
use rewritten_rust::zen::about::{add_event_listener, VersionKeyListener};

type Listener = VersionKeyListener<String>;

fn register(listeners: &mut Vec<Listener>, log: &Rc<RefCell<Vec<String>>>) {
    let log_copy = log.clone();
    let log_prevent = log.clone();
    add_event_listener(
        listeners,
        "keydown",
        |event: &String| event.clone(),
        move |event: &mut String| {
            log_prevent
                .borrow_mut()
                .push(format!("prevent_default:{event}"))
        },
        move || log_copy.borrow_mut().push("copy_build_info".to_string()),
    );
}

fn dispatch_all(listeners: &mut Vec<Listener>, event: &mut String) {
    for listener in listeners.iter_mut() {
        (listener.handler)(event);
    }
}

fn reference_activates(key: &str) -> bool {
    // Independent reference for :105: exact `==` comparisons, verbatim literals.
    key == "Enter" || key == " "
}

#[test]
fn unit_registration_appends_keydown_record() {
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let mut listeners: Vec<Listener> = Vec::new();
    register(&mut listeners, &log);
    assert_eq!(listeners.len(), 1);
    assert_eq!(listeners[0].event_type, "keydown"); // verbatim :104
    assert!(log.borrow().is_empty()); // registration itself fires nothing
}

#[test]
fn unit_enter_activates_prevent_then_copy() {
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let mut listeners: Vec<Listener> = Vec::new();
    register(&mut listeners, &log);
    let mut event = "Enter".to_string();
    dispatch_all(&mut listeners, &mut event);
    assert_eq!(
        *log.borrow(),
        vec![
            "prevent_default:Enter".to_string(),
            "copy_build_info".to_string(),
        ]
    );
}

#[test]
fn unit_space_activates_prevent_then_copy() {
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let mut listeners: Vec<Listener> = Vec::new();
    register(&mut listeners, &log);
    let mut event = " ".to_string(); // single space, verbatim :105
    dispatch_all(&mut listeners, &mut event);
    assert_eq!(
        *log.borrow(),
        vec![
            "prevent_default: ".to_string(),
            "copy_build_info".to_string(),
        ]
    );
}

#[test]
fn contract_pinned_literals_and_order() {
    // Pinned: event type "keydown" (:104); activation keys exactly "Enter"
    // and " " (:105 — == not includes); order preventDefault (:106) then
    // copyBuildInfo (:107); a near-miss key fires nothing.
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let mut listeners: Vec<Listener> = Vec::new();
    register(&mut listeners, &log);
    assert_eq!(listeners[0].event_type, "keydown");
    for key in ["Enter", " "] {
        let mut event = key.to_string();
        dispatch_all(&mut listeners, &mut event);
    }
    assert_eq!(
        *log.borrow(),
        vec![
            "prevent_default:Enter".to_string(),
            "copy_build_info".to_string(),
            "prevent_default: ".to_string(),
            "copy_build_info".to_string(),
        ]
    );
    let mut near_miss = "Enter ".to_string(); // trailing space: not " "
    dispatch_all(&mut listeners, &mut near_miss);
    assert_eq!(log.borrow().len(), 4); // unchanged
}

#[test]
fn edge_case_domain_vs_reference() {
    let keys = [
        "Enter",
        " ",
        "",
        "enter",
        "ENTER",
        "Enter ",
        " Enter",
        "En",
        "Ter",
        "Space",
        "space",
        "Tab",
        "Escape",
        "а",
        "е",
        "Enter\n",
        "\n",
        "\t",
        "\u{1F600}",
        "0",
        "Enter\u{0}",
        " \u{0}",
    ];
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let mut listeners: Vec<Listener> = Vec::new();
    register(&mut listeners, &log);
    for key in keys {
        log.borrow_mut().clear();
        let mut event = key.to_string();
        dispatch_all(&mut listeners, &mut event);
        if reference_activates(key) {
            assert_eq!(
                *log.borrow(),
                vec![
                    format!("prevent_default:{key}"),
                    "copy_build_info".to_string(),
                ],
                "key {key:?} should activate"
            );
        } else {
            assert!(log.borrow().is_empty(), "key {key:?} must not activate");
        }
    }
}

#[test]
fn no_state_deterministic() {
    // One registration shape, many dispatches: the listener is reusable
    // (FnMut), no hidden accumulation; two registrations fire independently.
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let mut listeners: Vec<Listener> = Vec::new();
    register(&mut listeners, &log);
    register(&mut listeners, &log);
    let mut event = "Enter".to_string();
    for _ in 0..10 {
        dispatch_all(&mut listeners, &mut event);
    }
    // 2 listeners x 10 dispatches x (prevent + copy).
    assert_eq!(log.borrow().len(), 40);
    assert!(log
        .borrow()
        .iter()
        .all(|entry| { entry == "prevent_default:Enter" || entry == "copy_build_info" }));
    // No state carry-over: a non-activating key still fires nothing.
    log.borrow_mut().clear();
    let mut other = "x".to_string();
    dispatch_all(&mut listeners, &mut other);
    assert!(log.borrow().is_empty());
    let mut again = "Enter".to_string();
    dispatch_all(&mut listeners, &mut again);
    assert_eq!(log.borrow().len(), 4); // both listeners fired again
}

#[test]
fn adversarial_payloads_verbatim_no_panic() {
    // Injection-style and unicode payloads pass through verbatim; only exact
    // "Enter"/" " activate; the prevent_default witness carries the event token.
    let payloads: Vec<String> = vec![
        String::new(),
        " ".to_string(),
        "\u{1F600}".to_string(),
        "quote'\"`\\".to_string(),
        "a\nb\tc".to_string(),
        "x".repeat(10_000),
        "<script>alert(1)</script>".to_string(),
        "0;--;DROP".to_string(),
        "Enter\u{0}".to_string(),
        "enter enter".to_string(),
    ];
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let mut listeners: Vec<Listener> = Vec::new();
    register(&mut listeners, &log);
    for payload in &payloads {
        log.borrow_mut().clear();
        let mut event = payload.clone();
        dispatch_all(&mut listeners, &mut event);
        if reference_activates(payload) {
            assert!(
                log.borrow()
                    .iter()
                    .any(|entry| entry == &format!("prevent_default:{payload}")),
                "payload {payload:?} should activate verbatim"
            );
        } else {
            assert!(log.borrow().is_empty(), "payload {payload:?} must be inert");
        }
    }
}
