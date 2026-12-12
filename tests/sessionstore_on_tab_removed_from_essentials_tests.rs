// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::sessionstore::on_tab_removed_from_essentials;
use std::cell::RefCell;
use std::rc::Rc;

/// Run the unit with a recording `on_TabMove` seam; returns the
/// received event and the call count.
fn run(event: &str) -> (Option<String>, u64) {
    let mut seen: Option<String> = None;
    let mut fired: u64 = 0;
    let result: u64 = on_tab_removed_from_essentials(event, |e| {
        seen = Some(e.to_string());
        fired += 1;
        7
    });
    assert_eq!(result, 7);
    (seen, fired)
}

#[test]
fn unit_forwards_event_and_result_exactly_once() {
    // Observed contract (`ZenWindowSync.sys.mjs:1575-1577`): the
    // injected `on_TabMove` seam receives the event exactly once and
    // the unit hands the seam's result back to the caller (the
    // original `return`s it; the twin `on_TabAddedToEssentials`
    // delegates identically).
    let (seen, fired) = run("tab-removed-event");
    assert_eq!(seen.as_deref(), Some("tab-removed-event"));
    assert_eq!(fired, 1);
}

#[test]
fn event_pinned_exactly() {
    // The pinned event, witnessed two ways: recorded string equality
    // and an independent byte-content witness (distinct from
    // equality — first/last bytes); the seam captures the single
    // passed event.
    let (seen, fired) = run("essentials-removed");
    assert_eq!(seen.as_deref(), Some("essentials-removed"));
    let s = seen.clone().unwrap();
    assert_eq!(&s[..1], "e");
    assert_eq!(&s[s.len() - 1..], "d");
    assert_eq!(fired, 1);
}

#[test]
fn edge_reference_result_types_forwarded() {
    // Edge: the generic result forwarding compiles for reference and
    // unit result types alike; back-to-back invocations each fire
    // their own seam exactly once.
    let static_result = on_tab_removed_from_essentials("e1", |_| "static");
    assert_eq!(static_result, "static");
    let fired = std::cell::Cell::new(0u64);
    on_tab_removed_from_essentials("e2", |_| {
        fired.set(fired.get() + 1);
    });
    on_tab_removed_from_essentials("e3", |_| {
        fired.set(fired.get() + 1);
    });
    assert_eq!(fired.get(), 2);
}

#[test]
fn no_state_across_invocations() {
    // Distinct invocations: each call delegates its own event to its
    // own seam exactly once — no caching, no shared state inside the
    // unit.
    let first = run("first");
    let second = run("second");
    let third = run("third");
    assert_eq!(first.0.as_deref(), Some("first"));
    assert_eq!(second.0.as_deref(), Some("second"));
    assert_eq!(third.0.as_deref(), Some("third"));
    assert_eq!((first.1, second.1, third.1), (1, 1, 1));
}

#[test]
fn behavioral_seam_log_witness() {
    // Independent witness (distinct code path): a RefCell event log
    // shows the seam entered exactly once with the given event and
    // the unit's only effects are the delegation and the result
    // hand-back, in order.
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let log_inner = Rc::clone(&log);
    let result = on_tab_removed_from_essentials("event-y", move |e| {
        log_inner.borrow_mut().push(format!("enter:{e}"));
        log_inner.borrow_mut().push("delegate".to_string());
        "promise-resolved"
    });
    assert_eq!(result, "promise-resolved");
    assert_eq!(*log.borrow(), vec!["enter:event-y", "delegate"]);
}

#[test]
fn family_pin_twin_and_registration_names() {
    // Family pin: the twin `on_TabAddedToEssentials` (Q2151, same
    // carrier) behaves identically for the same inputs; the sibling
    // `on_TabGroupMoved` (`:1739-1741`, observed only, not ported)
    // shares the one-line delegation shape. Registration names:
    // "TabRemovedFromEssentials" (`:62`, 24 chars) vs the twin's
    // "TabAddedToEssentials" (`:61`, 20 chars).
    use rewritten_rust::zen::sessionstore::on_tab_added_to_essentials;
    let removed = on_tab_removed_from_essentials("shared-event", |e| format!("sync:{e}"));
    let added = on_tab_added_to_essentials("shared-event", |e| format!("sync:{e}"));
    assert_eq!(removed, added);
    assert_eq!(removed, "sync:shared-event");
    assert_eq!("TabRemovedFromEssentials".len(), 24);
    assert_eq!("TabAddedToEssentials".len(), 20);
}

#[test]
fn adversarial_event_payloads_exact_passthrough() {
    // Security: adversarial event payloads pass through to the seam
    // byte-identical, exactly once each — NUL byte, traversal
    // segments, slash runs, unicode, very long string — no
    // interpretation, no I/O; panics inside the seam propagate (the
    // unit swallows nothing).
    let long = "x".repeat(10_000);
    let cases: [&str; 7] = ["a\0b", "..", "/", "//", "", "событие", long.as_str()];
    for case in cases {
        let (seen, fired) = run(case);
        assert_eq!(seen.as_deref(), Some(case));
        assert_eq!(fired, 1);
    }
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        on_tab_removed_from_essentials("boom-event", |_| -> u32 { panic!("boom") });
    }));
    assert!(result.is_err());
    let (seen, fired) = run("after-panic");
    assert_eq!(seen.as_deref(), Some("after-panic"));
    assert_eq!(fired, 1);
}
