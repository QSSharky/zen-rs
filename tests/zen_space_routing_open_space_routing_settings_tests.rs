// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `openSpaceRoutingSettings(parentWindow)`
// — `src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs:701`
// (Q2372 — size 5): the `customElements.get("zen-library")?.toggle
// ("space-routing")` branch — the host conducts the get; the port
// owns the VERBATIM literal. Citation: ZenSpaceRoutingManager.sys.mjs
// :701 — the queue row Q2372 (own line, exact, no range). Pins from
// probe b342_probe.js OS1-OS4 (Node host-language reimplementation;
// NOT original-code runs).
use rewritten_rust::zen::space_routing::routing_ops::open_space_routing_settings;
use std::cell::RefCell;

/// The IN-TEST reference — the presence model (the toggle fires ONLY
/// when the element was found; the argument is the VERBATIM literal).
fn ref_open(present: bool, calls: &RefCell<Vec<String>>) {
    if present {
        calls.borrow_mut().push("space-routing".to_string());
    }
}

fn run_open(present: bool) -> Vec<String> {
    let calls: RefCell<Vec<String>> = RefCell::new(Vec::new());
    if present {
        open_space_routing_settings(Some(|name: &str| calls.borrow_mut().push(name.to_string())));
    } else {
        open_space_routing_settings(None::<fn(&str)>);
    }
    calls.into_inner()
}

#[test]
fn unit_main_behavior() {
    // OS1: the element PRESENT — the toggle fires with the literal.
    assert_eq!(run_open(true), vec!["space-routing".to_string()]);
}

#[test]
fn unit_absent_element() {
    // OS2: the element ABSENT (None = undefined) — the ?. chain skips;
    // ZERO calls.
    assert_eq!(run_open(false), Vec::<String>::new());
}

#[test]
fn edge_literal_pin() {
    // OS3: the argument is EXACTLY "space-routing" (byte-pin — the
    // VERBATIM literal, the B227/B308 constants precedent).
    let calls = run_open(true);
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0], "space-routing");
}

#[test]
fn edge_single_call() {
    // The toggle fires EXACTLY ONCE per present call (no loop, no
    // repeat — the body is a single statement).
    let calls = run_open(true);
    assert_eq!(calls.iter().filter(|c| *c == "space-routing").count(), 1);
}

#[test]
fn edge_absent_zero_calls() {
    // The absent element — the closure is NEVER constructed by the
    // host (None) and the port calls nothing.
    let calls = run_open(false);
    assert_eq!(calls.len(), 0);
}

#[test]
fn behavioral_domain_reference() {
    // The reference model vs the port across the presence domain.
    for present in [true, false] {
        let calls: RefCell<Vec<String>> = RefCell::new(Vec::new());
        ref_open(present, &calls);
        let expected = calls.into_inner();
        assert_eq!(run_open(present), expected, "present={}", present);
    }
}

#[test]
fn purity_1000_calls() {
    // OS4: x1000 — deterministic call count per presence.
    for _ in 0..1000 {
        assert_eq!(run_open(true).len(), 1);
        assert_eq!(run_open(false).len(), 0);
    }
}
