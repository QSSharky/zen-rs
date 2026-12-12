// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::common::{add_event_listener, EventListener, EventListenerOptions};

fn reference_add_event_listener<T>(
    listeners: &mut Vec<EventListener<T>>,
    event_type: impl Into<String>,
    callback: T,
    options: Option<EventListenerOptions>,
) {
    // Independent test reference for `EventTarget.addEventListener`, no DOM/callback.
    listeners.push(EventListener::new(
        event_type,
        callback,
        options.unwrap_or_default(),
    ));
}

#[test]
fn unit_appends_event_listener_defaults() {
    let mut listeners = vec![];
    add_event_listener(&mut listeners, "click", "cb", None);
    assert_eq!(
        listeners,
        vec![EventListener::new(
            "click",
            "cb",
            EventListenerOptions {
                capture: false,
                once: false,
                passive: false
            }
        )]
    );
}

#[test]
fn unit_appends_options() {
    let mut listeners = vec![];
    add_event_listener(
        &mut listeners,
        "click",
        "cb",
        Some(EventListenerOptions {
            capture: true,
            once: true,
            passive: true,
        }),
    );
    assert_eq!(
        listeners[0].options,
        EventListenerOptions {
            capture: true,
            once: true,
            passive: true
        }
    );
}

#[test]
fn edge_order_duplicates_empty_event_type_preserved() {
    let mut listeners = vec![];
    add_event_listener(&mut listeners, "", "a", None);
    add_event_listener(&mut listeners, "", "a", None);
    add_event_listener(&mut listeners, "click", "b", None);
    assert_eq!(listeners.len(), 3);
    assert_eq!(listeners[0].event_type, "");
    assert_eq!(listeners[1].callback, "a");
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let mut actual = vec![];
    let mut expected = vec![];
    add_event_listener(&mut actual, "click", 1, None);
    reference_add_event_listener(&mut expected, "click", 1, None);
    add_event_listener(
        &mut actual,
        "change",
        2,
        Some(EventListenerOptions {
            capture: true,
            once: false,
            passive: true,
        }),
    );
    reference_add_event_listener(
        &mut expected,
        "change",
        2,
        Some(EventListenerOptions {
            capture: true,
            once: false,
            passive: true,
        }),
    );
    assert_eq!(actual, expected);
}

#[test]
fn security_inert_payloads_no_unsafe_no_panic_no_unknown_kind() {
    // `<script>`, `javascript:`, command-like event/callback data is inert; no DOM event, FFI, or command execution.
    let mut listeners = vec![];
    add_event_listener(
        &mut listeners,
        "<script>alert(1)</script>",
        "javascript:alert(1)",
        None,
    );
    add_event_listener(&mut listeners, "click", "; rm -rf /", None);
    assert_eq!(listeners.len(), 2);
}
