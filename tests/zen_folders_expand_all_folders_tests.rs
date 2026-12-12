// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::Cell;

use rewritten_rust::zen::folders::{expand_all_folders, ZenFoldersManager};

/// Build the injected manager receiver with a distinct observed member
/// value (the `max_subfolders` tag stands for the receiver identity —
/// the unit reads no member; model-level carrier, recorded).
fn manager(tag: usize) -> ZenFoldersManager {
    ZenFoldersManager {
        max_subfolders: tag,
    }
}

/// Run the unit; records what the `#setAllFoldersCollapsed` target saw
/// (the received receiver's tag, the received `collapsed` value, and the
/// call count).
fn run(m: &ZenFoldersManager) -> (Option<usize>, Option<bool>, u64) {
    let seen_tag: Cell<Option<usize>> = Cell::new(None);
    let seen_flag: Cell<Option<bool>> = Cell::new(None);
    let fired: Cell<u64> = Cell::new(0);
    expand_all_folders(m, |rec, flag| {
        seen_tag.set(Some(rec.max_subfolders));
        seen_flag.set(Some(flag));
        fired.set(fired.get() + 1);
    });
    (seen_tag.get(), seen_flag.get(), fired.get())
}

/// Independent reference model: the dispatch routing as a pure function of
/// the injected receiver — the target sees exactly the forwarded receiver
/// and the pinned `collapsed = false`. Distinct code path from the unit.
fn reference_route(tag: usize) -> (usize, bool) {
    (tag, false)
}

#[test]
fn unit_forwards_receiver_and_pinned_false() {
    // Observed contract (`ZenFolders.mjs:2403-2405`): the receiver and
    // `collapsed = false` reach the `#setAllFoldersCollapsed` target
    // exactly once (the awaited delegation; the async completion is
    // host-side).
    let (seen_tag, seen_flag, fired) = run(&manager(7));
    assert_eq!(seen_tag, Some(7));
    assert_eq!(seen_flag, Some(false));
    assert_eq!(fired, 1);
}

#[test]
fn edge_distinct_receivers_never_cross_wire() {
    // The receiver is a pass-through: extremes and neighbours each reach
    // the target as their own — never another receiver, never a fixed
    // one; the flag stays `false` in every cell.
    for tag in [0usize, 1, usize::MAX - 1, usize::MAX] {
        let (seen_tag, seen_flag, fired) = run(&manager(tag));
        assert_eq!(seen_tag, Some(tag), "tag={tag}");
        assert_eq!(seen_flag, Some(false), "tag={tag}");
        assert_eq!(fired, 1, "tag={tag}");
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Grid over distinct receiver tags: the target's view equals the
    // reference routing in every cell.
    for tag in [0usize, 3, 42, usize::MAX] {
        let (seen_tag, seen_flag, fired) = run(&manager(tag));
        let (route_tag, route_flag) = reference_route(tag);
        assert_eq!(seen_tag, Some(route_tag), "tag={tag}");
        assert_eq!(seen_flag, Some(route_flag), "tag={tag}");
        assert_eq!(fired, 1, "tag={tag}");
    }
}

#[test]
fn false_pin_never_true() {
    // The pinned argument is `false` in every run — never `true` (the
    // pair sibling `collapse_all_folders` Q0967 pins the inverse; this
    // unit pins expand), never absent, never a second dispatch.
    for _ in 0..3 {
        let (seen_tag, seen_flag, fired) = run(&manager(5));
        assert_eq!(seen_tag, Some(5));
        assert_eq!(seen_flag, Some(false));
        assert_eq!(fired, 1);
    }
}

#[test]
fn purity_repeated_calls_are_stable() {
    // No hidden state: repeated calls over the same receiver agree; the
    // receiver survives the call untouched.
    let m = manager(9);
    for _ in 0..3 {
        let (seen_tag, seen_flag, fired) = run(&m);
        assert_eq!(seen_tag, Some(9));
        assert_eq!(seen_flag, Some(false));
        assert_eq!(fired, 1);
    }
    assert_eq!(m.max_subfolders, 9);
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the unit has no string seam: the receiver is a
    // `usize` tag and the argument a `bool` (payloads not representable —
    // pinned by the signature), and the target's async body (the
    // `activeSpaceFolders` reads, the per-folder animation awaits) is
    // host state at the seam boundary. Nothing is interpreted, no DOM, no
    // command execution, no panic.
    for payload in ["<script>alert(1)</script>", "javascript:", "; rm -rf /"] {
        let _ = payload; // labeled; the type domain pins the surface away.
        let (seen_tag, seen_flag, fired) = run(&manager(2));
        assert_eq!(seen_tag, Some(2), "payload={payload:?}");
        assert_eq!(seen_flag, Some(false), "payload={payload:?}");
        assert_eq!(fired, 1, "payload={payload:?}");
    }
}
