// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::common::add_listener;

fn reference_add_listener<T>(listeners: &mut Vec<T>, listener: T) {
    listeners.push(listener);
}

#[test]
fn unit_appends_listener() {
    let mut listeners = vec![];
    add_listener(&mut listeners, "listener");
    assert_eq!(listeners, vec!["listener"]);
}

#[test]
fn edge_order_duplicates_preserved() {
    let mut listeners = vec!["a"];
    add_listener(&mut listeners, "a");
    add_listener(&mut listeners, "b");
    assert_eq!(listeners, vec!["a", "a", "b"]);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let mut actual = vec![];
    let mut expected = vec![];
    add_listener(&mut actual, 1);
    reference_add_listener(&mut expected, 1);
    add_listener(&mut actual, 2);
    reference_add_listener(&mut expected, 2);
    assert_eq!(actual, expected);
}

#[test]
fn security_inert_payloads_no_unsafe_no_panic_no_unknown_kind() {
    // `<script>`, `javascript:`, command-like listener data inert; no callback/DOM/FFI/command execution.
    let mut listeners = vec![];
    add_listener(&mut listeners, "<script>alert(1)</script>; rm -rf /");
    assert_eq!(listeners[0], "<script>alert(1)</script>; rm -rf /");
}
