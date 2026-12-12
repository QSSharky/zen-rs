// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::sessionstore::remove_sync_handler;
use std::cell::Cell;
use std::collections::HashSet;

/// Run the unit with a recording `Set.delete` seam; returns the
/// received handler and the call count.
fn run(handler: &str) -> (Option<String>, u64) {
    let mut seen: Option<String> = None;
    let mut fired: u64 = 0;
    remove_sync_handler(handler, |deleted| {
        seen = Some(deleted.to_string());
        fired += 1;
    });
    (seen, fired)
}

#[test]
fn unit_deletes_the_given_handler_exactly_once() {
    // Observed contract (`ZenWindowSync.sys.mjs:464-466`): the
    // injected `delete` seam (the `#syncHandlers.delete(aHandler)`
    // call) receives the given handler exactly once.
    let (seen, fired) = run("bound-handle-event");
    assert_eq!(seen.as_deref(), Some("bound-handle-event"));
    assert_eq!(fired, 1);
}

#[test]
fn deleted_handler_pinned_exactly() {
    // The pinned handler, witnessed two ways: recorded string
    // equality and an independent length witness (distinct from
    // string equality); the seam captures the single passed handler —
    // nothing else ever reaches it.
    let (seen, fired) = run("handler-pinned");
    assert_eq!(seen.as_deref(), Some("handler-pinned"));
    assert_eq!(seen.as_deref().map(str::len), Some(14));
    assert_eq!(fired, 1);
}

#[test]
fn edge_absent_handler_still_deletes_once_no_guard() {
    // Edge: the unit has no guard of its own (the sibling
    // `addSyncHandler` `:452-457` guards `!aHandler ||
    // this.#syncHandlers.has(aHandler)` — observed only, not ported):
    // even a handler absent from the host set still fires the delete
    // seam exactly once; `Set.delete`'s boolean return is discarded
    // by the original, so the seam and the unit are unit-typed.
    let mut set = HashSet::from([String::from("h1")]);
    let mut fired: u64 = 0;
    remove_sync_handler(&"ghost", |deleted| {
        fired += 1;
        set.remove(*deleted);
    });
    assert_eq!(fired, 1);
    assert_eq!(set.len(), 1);
    assert!(set.contains("h1"));
}

#[test]
fn only_the_passed_handler_reaches_the_seam() {
    // Distinct handlers: each invocation deletes only the one passed —
    // no caching, no cross-deletion, no swap.
    let (left_seen, _) = run("left-handler");
    let (right_seen, _) = run("right-handler");
    assert_eq!(left_seen.as_deref(), Some("left-handler"));
    assert_eq!(right_seen.as_deref(), Some("right-handler"));
    let mut set = HashSet::from([String::from("h1"), String::from("h2")]);
    remove_sync_handler(&"h1", |deleted| {
        set.remove(*deleted);
    });
    assert!(!set.contains("h1"));
    assert!(set.contains("h2"));
}

#[test]
fn behavioral_host_set_witness() {
    // Independent witness (distinct code path): a HashSet modelling
    // the host `#syncHandlers` (`:114`, `new Set()`) loses exactly the
    // target handler — mirroring the observed consumer
    // `ZenLiveFoldersManager.sys.mjs:77`
    // (`removeSyncHandler(this.#boundHandleEvent)`).
    let mut set = HashSet::from([
        String::from("bound-handle-event"),
        String::from("other-handler"),
        String::from("third-handler"),
    ]);
    let fired = Cell::new(0u64);
    remove_sync_handler(&"bound-handle-event", |deleted| {
        fired.set(fired.get() + 1);
        set.remove(*deleted);
    });
    assert_eq!(fired.get(), 1);
    assert_eq!(set.len(), 2);
    assert!(!set.contains("bound-handle-event"));
    assert!(set.contains("other-handler"));
    assert!(set.contains("third-handler"));
}

#[test]
fn family_pin_no_guard_unit_return_and_borrowed_handler() {
    // Family pin: (1) no guard — delete fires even for a never-added
    // handler (the sibling addSyncHandler guards, observed only);
    // (2) the unit returns `()` — compile-time witness via the
    // `()`-typed parameter; (3) the handler is borrowed, not
    // consumed — the caller keeps ownership and can delete the same
    // handler twice (idempotent `Set.delete` semantics, host-side).
    fn _returns_unit(_: ()) {}
    _returns_unit(remove_sync_handler(&"x", |_| {}));
    let mut set = HashSet::from([String::from("h1")]);
    remove_sync_handler(&"never-added", |deleted| {
        set.remove(*deleted);
    });
    assert_eq!(set.len(), 1);
    let handler = String::from("borrowed-handler");
    let mut fired: u64 = 0;
    remove_sync_handler(&handler, |deleted| {
        fired += 1;
        let _ = deleted;
    });
    remove_sync_handler(&handler, |deleted| {
        fired += 1;
        let _ = deleted;
    });
    assert_eq!(fired, 2);
    assert_eq!(handler, "borrowed-handler");
}

#[test]
fn adversarial_handler_values_exact_passthrough() {
    // Security: adversarial handler identities pass through to the
    // delete seam unchanged — NUL byte, traversal segments, slash
    // runs, unicode, very long string — exactly once each, no
    // interpretation, no I/O, no panic.
    let long = "x".repeat(10_000);
    let cases: [&str; 7] = ["a\0b", "..", "/", "//", "", "обработчик", long.as_str()];
    for case in cases {
        let (seen, fired) = run(case);
        assert_eq!(seen.as_deref(), Some(case));
        assert_eq!(fired, 1);
    }
    let mut set = HashSet::<String>::new();
    set.insert(long.clone());
    remove_sync_handler(&long, |deleted| {
        set.remove(deleted);
    });
    assert!(!set.contains(&long));
    assert!(set.is_empty());
}
