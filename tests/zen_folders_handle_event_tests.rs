// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `handleEvent(aEvent)` —
// `src/zen/folders/ZenFolders.mjs:313` (Q1121 — size 8): the
// event dispatcher (canon #32: the JS throw maps to
// Result<(), String>; the PORT owns the `on_{type}` template and
// the «Unexpected event {type}» message; the dispatch is two
// seams — the `in` existence check and the call). Pins from
// probe b148_probe.js P1–P3 (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenFolders.mjs:313 — the queue row Q1121 (exact line, no
// ranges). MODULE-PATH import (the B145/B146 precedent: three
// `handle_event` pre-exist across the zen-glob modules — no
// folders-level re-export).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::tab_event_handlers::handle_event;

/// The scenario — the set of method names the host `this` owns.
#[derive(Debug)]
struct Scen {
    methods: Vec<String>,
}

fn run(
    s: &Scen,
    event_type: &str,
    event: u64,
    log: &Rc<RefCell<Vec<String>>>,
) -> Result<(), String> {
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    handle_event(
        event_type,
        event,
        move |name| {
            l1.borrow_mut().push(format!("exists:{name}"));
            s.methods.iter().any(|m| m == name)
        },
        move |name, ev| {
            l2.borrow_mut().push(format!("dispatch:{name}:{ev}"));
        },
    )
}

/// Independent reference — an explicit membership check (a
/// different shape than the port's closure).
fn reference(s: &Scen, event_type: &str, event: u64) -> (Result<(), String>, Vec<String>) {
    let method_name = format!("on_{event_type}");
    let mut log = vec![format!("exists:{method_name}")];
    if s.methods.contains(&method_name) {
        log.push(format!("dispatch:{method_name}:{event}"));
        (Ok(()), log)
    } else {
        (Err(format!("Unexpected event {event_type}")), log)
    }
}

#[test]
fn unit_known_type_dispatches() {
    // P2: a known type → Ok(()); the dispatch seam fires with the
    // CONSTRUCTED name + the event handle.
    let s = Scen {
        methods: vec!["on_TabGrouped".to_string()],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    assert!(run(&s, "TabGrouped", 7, &log).is_ok());
    assert_eq!(
        *log.borrow(),
        vec![
            "exists:on_TabGrouped".to_string(),
            "dispatch:on_TabGrouped:7".to_string()
        ]
    );
}

#[test]
fn unit_template_construction() {
    // P1: the PORT owns the `on_{type}` template — the existence
    // seam receives the CONSTRUCTED name (the pin travels through
    // the seam argument).
    let s = Scen { methods: vec![] };
    let log = Rc::new(RefCell::new(Vec::new()));
    let _ = run(&s, "TabPinned", 1, &log);
    assert_eq!(*log.borrow(), vec!["exists:on_TabPinned".to_string()]);
}

#[test]
fn unit_unknown_type_throws() {
    // P3: an absent method → Err with the «Unexpected event {type}»
    // message (the PORT owns the message — canon #32).
    let s = Scen {
        methods: vec!["on_TabGrouped".to_string()],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, "Bogus", 9, &log);
    assert_eq!(got, Err("Unexpected event Bogus".to_string()));
}

#[test]
fn unit_no_dispatch_on_throw() {
    // P3b: the dispatch seam NEVER fires on the throw path.
    let s = Scen { methods: vec![] };
    let log = Rc::new(RefCell::new(Vec::new()));
    let _ = run(&s, "Nope", 3, &log);
    assert!(!log.borrow().iter().any(|e| e.starts_with("dispatch")));
}

#[test]
fn unit_dispatch_receives_event_verbatim() {
    // P2b: the event handle travels VERBATIM into the dispatch
    // seam (the method receives the SAME event object).
    let s = Scen {
        methods: vec!["on_X".to_string()],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    assert!(run(&s, "X", 42, &log).is_ok());
    assert!(log.borrow().contains(&"dispatch:on_X:42".to_string()));
}

#[test]
fn unit_error_message_prefix_verbatim() {
    // The message PREFIX «Unexpected event » is the port's
    // VERBATIM literal (a different type → a different message).
    let s = Scen { methods: vec![] };
    let log = Rc::new(RefCell::new(Vec::new()));
    assert_eq!(
        run(&s, "Weird", 0, &log),
        Err("Unexpected event Weird".to_string())
    );
    let log2 = Rc::new(RefCell::new(Vec::new()));
    assert_eq!(run(&s, "", 0, &log2), Err("Unexpected event ".to_string()));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The scenario matrix (method sets × types) against the
    // independent reference (results AND seam order).
    let scenarios = vec![
        Scen { methods: vec![] },
        Scen {
            methods: vec!["on_TabGrouped".to_string()],
        },
        Scen {
            methods: vec!["on_A".to_string(), "on_B".to_string()],
        },
    ];
    let types = ["TabGrouped", "A", "B", "Missing"];
    for (i, s) in scenarios.iter().enumerate() {
        for (j, &t) in types.iter().enumerate() {
            let event = (i * 10 + j) as u64;
            let log = Rc::new(RefCell::new(Vec::new()));
            let got = run(s, t, event, &log);
            let (want, want_log) = reference(s, t, event);
            assert_eq!(got, want, "scenario {i} type={t}");
            assert_eq!(*log.borrow(), want_log, "log scenario {i} type={t}");
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the identical result + seam record each time.
    let s = Scen {
        methods: vec!["on_TabGrouped".to_string()],
    };
    let (want, want_log) = reference(&s, "TabGrouped", 7);
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        assert_eq!(run(&s, "TabGrouped", 7, &log), want, "i={i}");
        assert_eq!(*log.borrow(), want_log, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // The event handle is OPAQUE — u64::MAX travels verbatim into
    // the dispatch seam (an identity, never arithmetic).
    let s = Scen {
        methods: vec!["on_Max".to_string()],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    assert!(run(&s, "Max", u64::MAX, &log).is_ok());
    assert!(log
        .borrow()
        .contains(&format!("dispatch:on_Max:{}", u64::MAX)));
}
