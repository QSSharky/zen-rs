// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `handle_next_event_internal` —
// zen_window_sync.rs.
// `src/zen/sessionstore/ZenWindowSync.sys.mjs:468` (Q2110): the
// synchronous event DISPATCH core — the port-owned `on_{type}`
// template + the typeof-function existence seam + the VERBATIM
// throw message + the result propagation. Probe b354_probe.js
// D1-D10. The dispatcher precedent handle_event (Q1121,
// ZenFolders) is name-only (the B348 lesson); the runner sibling
// run_on_all_windows (Q2104) is name-only.
use rewritten_rust::zen::sessionstore::handle_next_event_internal;
use std::cell::Cell;

const EV: u64 = 777; // the event handle (VERBATIM travel witness)

/// The existence seam over a fixed name set.
fn exists_in(names: &[&'static str]) -> impl Fn(&str) -> bool {
    let owned: Vec<String> = names.iter().map(|s| s.to_string()).collect();
    move |name: &str| owned.iter().any(|n| n == name)
}

#[test]
fn unit_dispatch_result_and_args() {
    // D1 — the handler exists: dispatch fires with the
    // constructed name + the event; the result propagates.
    let seen = Cell::new(0u64);
    let name_seen = std::cell::RefCell::new(String::new());
    let out = handle_next_event_internal(
        "TabPinned",
        EV,
        exists_in(&["on_TabPinned"]),
        |name: &str, event: u64| {
            name_seen.replace(name.to_string());
            seen.set(event);
            "handled".to_string()
        },
    );
    assert!(out.is_ok());
    assert_eq!(out.unwrap(), "handled");
    assert_eq!(name_seen.borrow().as_str(), "on_TabPinned");
    assert_eq!(seen.get(), EV);
}

#[test]
fn behavioral_template_name_pin() {
    // D2 — the template: BOTH seams receive the CONSTRUCTED name
    // `on_{type}` — NOT the raw type (canon #32 pin).
    let exists_arg = std::cell::RefCell::new(String::new());
    let dispatch_arg = std::cell::RefCell::new(String::new());
    handle_next_event_internal(
        "TabMove",
        EV,
        |name: &str| {
            exists_arg.replace(name.to_string());
            true
        },
        |name: &str, _: u64| {
            dispatch_arg.replace(name.to_string());
        },
    );
    assert_eq!(exists_arg.borrow().as_str(), "on_TabMove");
    assert_eq!(dispatch_arg.borrow().as_str(), "on_TabMove");
}

#[test]
fn edge_missing_handler_throw_message() {
    // D3 — the handler missing: the throw leg — the VERBATIM
    // «No handler for event type: » message with the type.
    let out = handle_next_event_internal("TabPinned", EV, exists_in(&[]), |_, _| {});
    assert!(out.is_err());
    assert_eq!(out.err().unwrap(), "No handler for event type: TabPinned");
}

#[test]
fn edge_throw_never_dispatches() {
    // D4 — the existence check PRECEDES the call: the throw leg
    // NEVER dispatches.
    let fired = Cell::new(false);
    let out = handle_next_event_internal("X", EV, exists_in(&[]), |_, _| {
        fired.set(true);
    });
    assert!(out.is_err());
    assert!(!fired.get());
}

#[test]
fn behavioral_event_handle_verbatim() {
    // D5 — the event handle travels VERBATIM into the dispatch
    // seam (the method receives the SAME event).
    let seen = Cell::new(0u64);
    handle_next_event_internal("T", EV, exists_in(&["on_T"]), |_: &str, event: u64| {
        seen.set(event);
    });
    assert_eq!(seen.get(), EV);
}

#[test]
fn edge_falsy_results_propagate() {
    // D6 — the result PROPAGATES as-is: 0/None/"" ride through
    // (the port does NOT truthiness-check the handler result).
    let z = handle_next_event_internal("T", EV, exists_in(&["on_T"]), |_, _| 0);
    let n = handle_next_event_internal("T", EV, exists_in(&["on_T"]), |_, _| Option::<u64>::None);
    let s = handle_next_event_internal("T", EV, exists_in(&["on_T"]), |_, _| "");
    assert_eq!(z.unwrap(), 0);
    assert_eq!(n.unwrap(), None);
    assert_eq!(s.unwrap(), "");
}

#[test]
fn purity_deterministic() {
    // D7 — identical inputs, identical trajectories (x2).
    let run = || handle_next_event_internal("T", EV, exists_in(&["on_T"]), |_, _| "v");
    assert_eq!(run().unwrap(), "v");
    assert_eq!(run().unwrap(), "v");
}

#[test]
fn behavioral_exists_seam_receives_constructed_name() {
    // D8 — the EXISTENCE seam receives the CONSTRUCTED name (the
    // template is pinned through the seam argument).
    let seen = std::cell::RefCell::new(String::new());
    let out = handle_next_event_internal(
        "SSWindowClosing",
        EV,
        |name: &str| {
            seen.replace(name.to_string());
            false
        },
        |_, _| {},
    );
    assert!(out.is_err());
    assert_eq!(seen.borrow().as_str(), "on_SSWindowClosing");
}

#[test]
fn behavioral_dispatch_fires_once() {
    // D9 — dispatch fires EXACTLY ONCE when the handler exists.
    let fired = Cell::new(0u64);
    let _ = handle_next_event_internal("T", EV, exists_in(&["on_T"]), |_, _| {
        fired.set(fired.get() + 1);
    });
    assert_eq!(fired.get(), 1);
}

#[test]
fn edge_empty_event_type() {
    // D10 — the EMPTY event type: the template `on_` + the
    // message with the empty interpolation (edge).
    let out = handle_next_event_internal("", EV, exists_in(&[]), |_, _| {});
    assert!(out.is_err());
    assert_eq!(out.err().unwrap(), "No handler for event type: ");
}
