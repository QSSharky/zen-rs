// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::Cell;

use rewritten_rust::zen::folders::{unload_all_tabs, FolderEvent, ZenFolderHandle};

/// Build the injected folder carrier with a distinct identity tag.
fn folder(identity: u64) -> ZenFolderHandle {
    ZenFolderHandle { identity }
}

/// Build the injected event carrier with a distinct identity tag.
fn event(identity: u64) -> FolderEvent {
    FolderEvent { identity }
}

/// Run the unit; records what the unload target saw (the received folder's
/// identity, the received event's identity, the received `noClose` value,
/// and the call count).
fn run(
    folder_carrier: ZenFolderHandle,
    event_carrier: FolderEvent,
) -> (Option<u64>, Option<u64>, Option<bool>, u64) {
    let seen_folder: Cell<Option<u64>> = Cell::new(None);
    let seen_event: Cell<Option<u64>> = Cell::new(None);
    let seen_no_close: Cell<Option<bool>> = Cell::new(None);
    let fired: Cell<u64> = Cell::new(0);
    unload_all_tabs(
        folder_carrier,
        event_carrier,
        |rec_folder, rec_event, no_close| {
            seen_folder.set(Some(rec_folder.identity));
            seen_event.set(Some(rec_event.identity));
            seen_no_close.set(Some(no_close));
            fired.set(fired.get() + 1);
        },
    );
    (
        seen_folder.get(),
        seen_event.get(),
        seen_no_close.get(),
        fired.get(),
    )
}

/// Independent reference model: the dispatch routing as a pure function of
/// the injected carriers — the target sees exactly the forwarded folder and
/// event, and the pinned `noClose = true`. Distinct code path from the unit.
fn reference_route(folder_id: u64, event_id: u64) -> (u64, u64, bool) {
    (folder_id, event_id, true)
}

#[test]
fn unit_forwards_receiver_event_and_pinned_no_close() {
    // Observed contract (`ZenFolder.mjs:261-263`): the receiver, the event,
    // and `noClose = true` reach the `#unloadAllActiveTabs` target exactly
    // once (the un-awaited fire-and-forget shape).
    let (seen_folder, seen_event, seen_no_close, fired) = run(folder(7), event(11));
    assert_eq!(seen_folder, Some(7));
    assert_eq!(seen_event, Some(11));
    assert_eq!(seen_no_close, Some(true));
    assert_eq!(fired, 1);
}

#[test]
fn edge_extreme_identity_tags() {
    // Both carriers are model-level u64 tags: extremes and neighbours pass
    // through untouched — the unit performs no arithmetic on them.
    for id in [0u64, 1, u64::MAX - 1, u64::MAX] {
        let (seen_folder, seen_event, seen_no_close, fired) = run(folder(id), event(id));
        assert_eq!(seen_folder, Some(id), "id={id}");
        assert_eq!(seen_event, Some(id), "id={id}");
        assert_eq!(seen_no_close, Some(true), "id={id}");
        assert_eq!(fired, 1, "id={id}");
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Grid over distinct folder/event tags: the target's view equals the
    // reference routing in every cell.
    for (folder_id, event_id) in [(0u64, 0u64), (1, 2), (7, u64::MAX), (u64::MAX / 2, 3)] {
        let (seen_folder, seen_event, seen_no_close, fired) =
            run(folder(folder_id), event(event_id));
        let (route_folder, route_event, route_no_close) = reference_route(folder_id, event_id);
        assert_eq!(seen_folder, Some(route_folder), "folder_id={folder_id}");
        assert_eq!(seen_event, Some(route_event), "event_id={event_id}");
        assert_eq!(seen_no_close, Some(route_no_close));
        assert_eq!(fired, 1);
    }
}

#[test]
fn no_close_and_receiver_pin() {
    // The `noClose` argument is pinned to `true` (never `false`, never the
    // method's default) in every run; distinct identity tags pin the
    // receiver and event selections: each call's target follows its own
    // arguments (never another carrier, never a fixed one).
    for _ in 0..3 {
        let (seen_folder, seen_event, seen_no_close, fired) = run(folder(1), event(2));
        assert_eq!(seen_folder, Some(1));
        assert_eq!(seen_event, Some(2));
        assert_eq!(seen_no_close, Some(true));
        assert_eq!(fired, 1);
    }
    let (seen_folder, seen_event, seen_no_close, _) = run(folder(3), event(4));
    assert_eq!(seen_folder, Some(3));
    assert_eq!(seen_event, Some(4));
    assert_eq!(seen_no_close, Some(true));
}

#[test]
fn purity_repeated_calls_are_stable() {
    // No hidden state: repeated calls over the same carriers agree; the
    // carriers are `Copy` and survive the call untouched.
    let folder_carrier = folder(42);
    let event_carrier = event(43);
    for _ in 0..3 {
        let (seen_folder, seen_event, seen_no_close, fired) = run(folder_carrier, event_carrier);
        assert_eq!(seen_folder, Some(42));
        assert_eq!(seen_event, Some(43));
        assert_eq!(seen_no_close, Some(true));
        assert_eq!(fired, 1);
    }
    assert_eq!(folder_carrier.identity, 42);
    assert_eq!(event_carrier.identity, 43);
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the unit has no string seam: both carriers are u64 tags
    // (payloads not representable — pinned by the type), and the unload
    // target's async body (the `gZenPinnedTabManager.onCloseTabShortcut`
    // call, the tab reads) is host state at the seam boundary. Nothing is
    // interpreted, no DOM, no command execution, no panic.
    for payload in ["<script>alert(1)</script>", "javascript:", "; rm -rf /"] {
        let _ = payload; // labeled; the type domain pins the surface away.
        let (seen_folder, seen_event, seen_no_close, fired) = run(folder(9), event(10));
        assert_eq!(seen_folder, Some(9), "payload={payload:?}");
        assert_eq!(seen_event, Some(10), "payload={payload:?}");
        assert_eq!(seen_no_close, Some(true), "payload={payload:?}");
        assert_eq!(fired, 1, "payload={payload:?}");
    }
}
