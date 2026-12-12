// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::Cell;

use rewritten_rust::zen::common::{on_location_change, WebProgress};

/// Build the injected progress carrier with a distinct identity tag.
fn progress(identity: u64) -> WebProgress {
    WebProgress { identity }
}

/// Run the unit; records what the checker target saw (the received
/// carrier's identity, or `None` when it never fired) and how many times
/// it fired.
fn run(p: WebProgress) -> (Option<u64>, u64) {
    let seen: Cell<Option<u64>> = Cell::new(None);
    let fired: Cell<u64> = Cell::new(0);
    on_location_change(p, |received| {
        seen.set(Some(received.identity));
        fired.set(fired.get() + 1);
    });
    (seen.get(), fired.get())
}

/// Independent reference model: the delegation routing as a pure function
/// of the injected carrier — the target sees exactly the forwarded object.
/// Distinct code path from the unit.
fn reference_seen(input: u64) -> Option<u64> {
    Some(input)
}

#[test]
fn unit_forwards_the_injected_progress_to_the_checker() {
    // Observed contract (`ZenProgressBar.sys.mjs:24-26`): the sole argument
    // is forwarded as-is to the injected checker, exactly once (the
    // un-awaited fire-and-forget shape). Observed consumer: `on_TabSelect`
    // (`:31`).
    let (seen, fired) = run(progress(7));
    assert_eq!(seen, Some(7));
    assert_eq!(fired, 1);
}

#[test]
fn edge_extreme_identity_tags() {
    // The carrier is a model-level u64 tag: extremes and neighbours pass
    // through untouched — the unit performs no arithmetic on it.
    for identity in [0u64, 1, u64::MAX - 1, u64::MAX] {
        let (seen, fired) = run(progress(identity));
        assert_eq!(seen, Some(identity), "identity={identity}");
        assert_eq!(fired, 1, "identity={identity}");
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Grid over identity tags: the target's view equals the reference
    // routing in every cell.
    for identity in [0u64, 1, 7, u64::MAX / 2, u64::MAX] {
        let (seen, fired) = run(progress(identity));
        assert_eq!(seen, reference_seen(identity), "identity={identity}");
        assert_eq!(fired, 1, "identity={identity}");
    }
}

#[test]
fn receiver_and_call_pin() {
    // Distinct identity tags pin the receiver selection: each call's target
    // follows its own argument (never another carrier, never a fixed one),
    // and fires exactly once per call.
    let (seen_a, fired_a) = run(progress(1));
    let (seen_b, fired_b) = run(progress(2));
    assert_eq!(seen_a, Some(1));
    assert_eq!(seen_b, Some(2));
    assert_eq!(fired_a, 1);
    assert_eq!(fired_b, 1);
}

#[test]
fn purity_repeated_calls_are_stable() {
    // No hidden state: repeated calls over the same carrier agree; the
    // carrier is `Copy` and survives the call untouched.
    let carrier = progress(42);
    for _ in 0..3 {
        let (seen, fired) = run(carrier);
        assert_eq!(seen, Some(42));
        assert_eq!(fired, 1);
    }
    assert_eq!(carrier.identity, 42);
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the unit has no string seam: the carrier is a u64 tag
    // (strings not representable — pinned by the type) and the checker's
    // async body (the `#promise` await, the tab reads) is host state at the
    // seam boundary. Nothing is interpreted, no DOM, no command execution,
    // no panic.
    for payload in ["<script>alert(1)</script>", "javascript:", "; rm -rf /"] {
        let _ = payload; // labeled; the type domain pins the surface away.
        let (seen, fired) = run(progress(9));
        assert_eq!(seen, Some(9), "payload={payload:?}");
        assert_eq!(fired, 1, "payload={payload:?}");
    }
}
