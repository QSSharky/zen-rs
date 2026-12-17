// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#dispatchEventFromScrollbox(type)`
// — `src/zen/spaces/ZenSpace.mjs:368` (Q2536): the scrollbox event
// dispatch with the empty-options CustomEvent. Pins from probe
// b124_probe.js P2/P7 (Node v24 host-language reimplementation;
// NOT original-code runs).
use rewritten_rust::zen::spaces::{dispatch_event_from_scrollbox, SpaceCustomEvent};

#[test]
fn unit_type_passthrough() {
    // P2a: the event type passes through UNTOUCHED.
    let mut seen = String::new();
    dispatch_event_from_scrollbox("overflow", |event| seen = event.event_type);
    assert_eq!(seen, "overflow");
}

#[test]
fn unit_empty_options_quirk() {
    // P2b: the `new CustomEvent(type, {})` — the EMPTY options
    // object, pinned as data.
    let mut seen = SpaceCustomEvent {
        event_type: String::new(),
        options_empty: false,
    };
    dispatch_event_from_scrollbox("underflow", |event| seen = event);
    assert!(seen.options_empty);
}

#[test]
fn unit_full_record_shape() {
    // The record carries BOTH fields (type + the options witness).
    let seen = std::cell::RefCell::new(None::<SpaceCustomEvent>);
    dispatch_event_from_scrollbox("custom-type", |event| *seen.borrow_mut() = Some(event));
    let event = seen.borrow().clone().unwrap_or(SpaceCustomEvent {
        event_type: String::new(),
        options_empty: false,
    });
    assert_eq!(event.event_type, "custom-type");
    assert!(event.options_empty);
}

#[test]
fn unit_single_fire_per_call() {
    // EXACTLY one dispatch per call (no double-fire).
    let calls = std::cell::Cell::new(0_usize);
    dispatch_event_from_scrollbox("overflow", |_| calls.set(calls.get() + 1));
    dispatch_event_from_scrollbox("underflow", |_| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 2);
}

#[test]
fn unit_arbitrary_types() {
    // The type is data: arbitrary strings pass through verbatim
    // (the port does not restrict the type domain).
    for event_type in ["", "overflow", "underflow", "a".repeat(100).as_str()] {
        let mut seen = String::new();
        dispatch_event_from_scrollbox(event_type, |event| seen = event.event_type);
        assert_eq!(seen, event_type);
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference (ZenSpace.mjs:369): the record built
    // with struct-update syntax instead of the literal.
    for event_type in ["overflow", "underflow", "x"] {
        let mut got = SpaceCustomEvent {
            event_type: String::new(),
            options_empty: false,
        };
        dispatch_event_from_scrollbox(event_type, |event| got = event);
        let expected = SpaceCustomEvent {
            event_type: event_type.to_string(),
            ..got
        };
        assert_eq!(got.event_type, expected.event_type);
        assert!(got.options_empty);
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — the identical record each time.
    for _ in 0..1000 {
        let got = std::cell::RefCell::new(None::<SpaceCustomEvent>);
        dispatch_event_from_scrollbox("overflow", |event| *got.borrow_mut() = Some(event));
        let event = got.borrow().clone().unwrap_or(SpaceCustomEvent {
            event_type: String::new(),
            options_empty: false,
        });
        assert_eq!(event.event_type, "overflow");
        assert!(event.options_empty);
    }
}

#[test]
fn security_no_surface() {
    // The domain is &str + seam: hostile types are inert data
    // (stringified into the record, never interpreted).
    let mut seen = String::new();
    dispatch_event_from_scrollbox("<script>alert(1)</script>", |event| seen = event.event_type);
    assert_eq!(seen, "<script>alert(1)</script>");
}
