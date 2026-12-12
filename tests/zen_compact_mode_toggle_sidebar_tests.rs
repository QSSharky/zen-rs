// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::Cell;

use rewritten_rust::zen::common::NavToolbox;
use rewritten_rust::zen::compact_mode::{toggle_sidebar, ZEN_USER_SHOW_ATTR};

/// Build the injected toolbox carrier with a distinct identity tag.
fn toolbox(identity: u64) -> NavToolbox {
    NavToolbox { identity }
}

/// Run the unit; records what the toggle target saw (the received carrier's
/// identity, the received attribute name, and the call count).
fn run(carrier: NavToolbox) -> (Option<u64>, Option<String>, u64) {
    let seen: Cell<Option<u64>> = Cell::new(None);
    let name: Cell<Option<String>> = Cell::new(None);
    let fired: Cell<u64> = Cell::new(0);
    toggle_sidebar(carrier, |received, attribute| {
        seen.set(Some(received.identity));
        name.set(Some(attribute.to_owned()));
        fired.set(fired.get() + 1);
    });
    (seen.get(), name.take(), fired.get())
}

/// Independent reference model: the dispatch routing as a pure function of
/// the injected receiver — the target sees exactly the forwarded toolbox and
/// the pinned attribute literal (its own copy). Distinct code path from the
/// unit.
fn reference_route(input: u64) -> (u64, &'static str) {
    (input, "zen-user-show")
}

#[test]
fn unit_forwards_the_receiver_with_the_pinned_attribute() {
    // Observed contract (`ZenCompactMode.mjs:602-604`): the receiver (the
    // `sidebar` getter's `gNavToolbox` value) and the attribute literal
    // reach the toggle target exactly once.
    let (seen, name, fired) = run(toolbox(7));
    assert_eq!(seen, Some(7));
    assert_eq!(name.as_deref(), Some("zen-user-show"));
    assert_eq!(fired, 1);
}

#[test]
fn edge_extreme_identity_tags() {
    // The carrier is a model-level u64 tag: extremes and neighbours pass
    // through untouched — the unit performs no arithmetic on it.
    for identity in [0u64, 1, u64::MAX - 1, u64::MAX] {
        let (seen, name, fired) = run(toolbox(identity));
        assert_eq!(seen, Some(identity), "identity={identity}");
        assert_eq!(
            name.as_deref(),
            Some("zen-user-show"),
            "identity={identity}"
        );
        assert_eq!(fired, 1, "identity={identity}");
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Grid over identity tags: the target's view equals the reference
    // routing in every cell.
    for identity in [0u64, 1, 7, u64::MAX / 2, u64::MAX] {
        let (seen, name, fired) = run(toolbox(identity));
        let (route_id, route_name) = reference_route(identity);
        assert_eq!(seen, Some(route_id), "identity={identity}");
        assert_eq!(name.as_deref(), Some(route_name), "identity={identity}");
        assert_eq!(fired, 1, "identity={identity}");
    }
}

#[test]
fn attribute_literal_and_receiver_pin() {
    // The attribute name is built from the observed characters (independent
    // of the constant's own spelling) and compared with it.
    let expected: String = [
        'z', 'e', 'n', '-', 'u', 's', 'e', 'r', '-', 's', 'h', 'o', 'w',
    ]
    .into_iter()
    .collect();
    assert_eq!(ZEN_USER_SHOW_ATTR, expected.as_str());
    // Distinct identity tags pin the receiver selection: each call's target
    // follows its own argument (never another carrier, never a fixed one),
    // and fires exactly once per call.
    let (seen_a, _, fired_a) = run(toolbox(1));
    let (seen_b, _, fired_b) = run(toolbox(2));
    assert_eq!(seen_a, Some(1));
    assert_eq!(seen_b, Some(2));
    assert_eq!(fired_a, 1);
    assert_eq!(fired_b, 1);
}

#[test]
fn purity_repeated_calls_are_stable() {
    // No hidden state: repeated calls over the same carrier agree; the
    // carrier is `Copy` and survives the call untouched.
    let carrier = toolbox(42);
    for _ in 0..3 {
        let (seen, name, fired) = run(carrier);
        assert_eq!(seen, Some(42));
        assert_eq!(name.as_deref(), Some("zen-user-show"));
        assert_eq!(fired, 1);
    }
    assert_eq!(carrier.identity, 42);
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the unit's only string seam is the pinned attribute
    // literal (a `&'static str` constant, not an input), and the receiver is
    // a u64 tag (payloads not representable — pinned by the type). The
    // toggle target's DOM body is host state at the seam boundary. Nothing
    // is interpreted, no DOM, no command execution, no panic.
    for payload in ["<script>alert(1)</script>", "javascript:", "; rm -rf /"] {
        let _ = payload; // labeled; the type domain pins the surface away.
        let (seen, name, fired) = run(toolbox(9));
        assert_eq!(seen, Some(9), "payload={payload:?}");
        assert_eq!(
            name.as_deref(),
            Some("zen-user-show"),
            "payload={payload:?}"
        );
        assert_eq!(fired, 1, "payload={payload:?}");
    }
}
