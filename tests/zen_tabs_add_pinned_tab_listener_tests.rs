// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::tabs::{add_pinned_tab_listener, PinnedTabListener};

fn reference_add_pinned_tab_listener(handlers: &[&str]) -> Vec<PinnedTabListener> {
    // Independent test reference for the original push-only registration; no callbacks/dispatch.
    let mut listeners = Vec::new();
    for handler in handlers {
        listeners.push(PinnedTabListener {
            handler: (*handler).to_string(),
        });
    }
    listeners
}

#[test]
fn unit_single_listener_appended() {
    let mut listeners = Vec::new();
    add_pinned_tab_listener(&mut listeners, "on_pinned_tab_event");
    assert_eq!(listeners.len(), 1);
    assert_eq!(listeners[0].handler, "on_pinned_tab_event");
}

#[test]
fn unit_append_order_and_duplicates_preserved() {
    // Original `#listeners.push` keeps insertion order and allows duplicate registrations.
    let mut listeners = Vec::new();
    add_pinned_tab_listener(&mut listeners, "first");
    add_pinned_tab_listener(&mut listeners, "second");
    add_pinned_tab_listener(&mut listeners, "first");
    let handlers: Vec<_> = listeners.iter().map(|l| l.handler.as_str()).collect();
    assert_eq!(handlers, ["first", "second", "first"]);
}

#[test]
fn edge_empty_handler_not_filtered() {
    let mut listeners = Vec::new();
    add_pinned_tab_listener(&mut listeners, "");
    assert_eq!(listeners.len(), 1);
    assert_eq!(listeners[0].handler, "");
}

#[test]
fn edge_unknown_and_unicode_handler_not_silently_dropped() {
    let mut listeners = Vec::new();
    add_pinned_tab_listener(&mut listeners, "unknown-handler::weird");
    add_pinned_tab_listener(&mut listeners, "обработчик-✓");
    let handlers: Vec<_> = listeners.iter().map(|l| l.handler.as_str()).collect();
    assert_eq!(handlers, ["unknown-handler::weird", "обработчик-✓"]);
}

#[test]
fn edge_separate_observer_lists_independent() {
    let mut a = Vec::new();
    let mut b = Vec::new();
    add_pinned_tab_listener(&mut a, "x");
    add_pinned_tab_listener(&mut b, "y");
    assert_eq!(a.len(), 1);
    assert_eq!(b.len(), 1);
    assert_eq!(a[0].handler, "x");
    assert_eq!(b[0].handler, "y");
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let handlers = ["on_pinned_tab_event", "on_pinned_tab_event", "other"];
    let mut listeners = Vec::new();
    for handler in handlers {
        add_pinned_tab_listener(&mut listeners, handler);
    }
    assert_eq!(listeners, reference_add_pinned_tab_listener(&handlers));
}

#[test]
fn security_inert_payloads_stored_verbatim_no_execution() {
    // Inert `<script>`, `javascript:`, command-like handlers are data; no callback invocation, no FFI/command.
    let mut listeners = Vec::new();
    add_pinned_tab_listener(&mut listeners, "<script>alert(1)</script>");
    add_pinned_tab_listener(&mut listeners, "javascript:alert(1)");
    add_pinned_tab_listener(&mut listeners, "; rm -rf /");
    add_pinned_tab_listener(&mut listeners, "<script>");
    assert_eq!(listeners.len(), 4);
    assert_eq!(listeners[0].handler, "<script>alert(1)</script>");
    assert_eq!(listeners[1].handler, "javascript:alert(1)");
    assert_eq!(listeners[2].handler, "; rm -rf /");
    assert_eq!(listeners[3].handler, "<script>");
}
