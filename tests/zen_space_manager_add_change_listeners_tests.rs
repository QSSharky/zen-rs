// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::spaces::{add_change_listeners, ChangeListener, ChangeListenerOptions};

fn reference_add_change_listeners<T>(
    change_listeners: &mut Vec<ChangeListener<T>>,
    func: T,
    opts: Option<ChangeListenerOptions>,
) {
    // Independent test reference for `_changeListeners.push({func,opts})` default `{once:false}`.
    change_listeners.push(ChangeListener::new(func, opts.unwrap_or_default()));
}

#[test]
fn unit_appends_listener_default_once_false() {
    let mut listeners = vec![];
    add_change_listeners(&mut listeners, "f", None);
    assert_eq!(
        listeners,
        vec![ChangeListener::new(
            "f",
            ChangeListenerOptions { once: false }
        )]
    );
}

#[test]
fn unit_appends_listener_with_once_true() {
    let mut listeners = vec![];
    add_change_listeners(
        &mut listeners,
        "f",
        Some(ChangeListenerOptions { once: true }),
    );
    assert_eq!(
        listeners,
        vec![ChangeListener::new(
            "f",
            ChangeListenerOptions { once: true }
        )]
    );
}

#[test]
fn edge_existing_order_and_duplicates_preserved() {
    let mut listeners = vec![ChangeListener::new(
        "a",
        ChangeListenerOptions { once: false },
    )];
    add_change_listeners(&mut listeners, "a", None);
    add_change_listeners(
        &mut listeners,
        "b",
        Some(ChangeListenerOptions { once: true }),
    );
    assert_eq!(listeners.len(), 3);
    assert_eq!(listeners[0].func, "a");
    assert_eq!(listeners[1].func, "a");
    assert_eq!(listeners[2].func, "b");
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let mut actual = vec![];
    let mut expected = vec![];
    add_change_listeners(&mut actual, 1, None);
    reference_add_change_listeners(&mut expected, 1, None);
    add_change_listeners(&mut actual, 2, Some(ChangeListenerOptions { once: true }));
    reference_add_change_listeners(&mut expected, 2, Some(ChangeListenerOptions { once: true }));
    assert_eq!(actual, expected);
}

#[test]
fn security_inert_payloads_no_unsafe_no_panic_no_unknown_kind() {
    // `func` is inert data in this core; no JS callback invocation, DOM event, FFI, or command execution.
    let mut listeners = vec![];
    add_change_listeners(&mut listeners, "<script>alert(1)</script>; rm -rf /", None);
    assert_eq!(listeners[0].func, "<script>alert(1)</script>; rm -rf /");
}
