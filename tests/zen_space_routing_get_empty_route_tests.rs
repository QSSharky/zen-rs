// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getEmptyRoute()` —
// `src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs:710`
// (Q2373 — size 8): the empty-route factory — the uuid rides from
// the host seam; the three literals are VERBATIM. Citation:
// ZenSpaceRoutingManager.sys.mjs:710 — the queue row Q2373 (own
// line, exact, no range). Pins from probe b342_probe.js ER1-ER5
// (Node host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::space_routing::routing_ops::{get_empty_route, RouteRecord};

/// The IN-TEST reference — the factory model (the uuid rides; the
/// literals are fixed).
fn ref_get_empty_route(uuid: &str) -> RouteRecord {
    RouteRecord {
        id: uuid.to_string(),
        reference: String::new(),
        open_in: "most-recent-space".to_string(),
        match_type: "contains".to_string(),
    }
}

#[test]
fn unit_main_behavior() {
    // ER1: the three VERBATIM literals (reference/openIn/matchType).
    let route = get_empty_route(|| "UUID-X".to_string());
    assert_eq!(route.reference, "");
    assert_eq!(route.open_in, "most-recent-space");
    assert_eq!(route.match_type, "contains");
}

#[test]
fn unit_uuid_seam() {
    // ER2: the uuid rides from the seam VERBATIM (no transform).
    let route = get_empty_route(|| "custom-uuid-42".to_string());
    assert_eq!(route.id, "custom-uuid-42");
}

#[test]
fn edge_seam_fires_once() {
    // ER3: the seam fires EXACTLY once per call.
    use std::cell::RefCell;
    let count = RefCell::new(0);
    let route = get_empty_route(|| {
        *count.borrow_mut() += 1;
        "U".to_string()
    });
    assert_eq!(*count.borrow(), 1);
    assert_eq!(route.id, "U");
}

#[test]
fn edge_literals_stable() {
    // ER4: x1000 — the literals are stable; the id follows the seam.
    for i in 0..1000 {
        let route = get_empty_route(|| format!("U{}", i));
        assert_eq!(route.reference, "");
        assert_eq!(route.open_in, "most-recent-space");
        assert_eq!(route.match_type, "contains");
        assert_eq!(route.id, format!("U{}", i));
    }
}

#[test]
fn edge_uuid_domain() {
    // ER5: uuid-domain independence — any uuid gives the same
    // literals (the literals never depend on the seam result).
    for uuid in ["a", "", "long-uuid-42", "юникод-uuid"] {
        let route = get_empty_route(move || uuid.to_string());
        assert_eq!(route.open_in, "most-recent-space");
        assert_eq!(route.match_type, "contains");
        assert_eq!(route.reference, "");
    }
}

#[test]
fn behavioral_domain_reference() {
    // The reference model vs the port across the uuid domain.
    for uuid in ["U1", "U2", "uuid-xyz", ""] {
        let expected = ref_get_empty_route(uuid);
        let actual = get_empty_route(|| uuid.to_string());
        assert_eq!(actual, expected, "uuid {:?}", uuid);
    }
}

#[test]
fn family_contrast_with_draft() {
    // The B237 Draft sibling: the sections-module Draft carries the
    // SAME literals (reference ""/matchType "contains"/openIn
    // MOST_RECENT_SPACE) — the difference is the id (Draft: null
    // handle; the factory product: the uuid). The constant
    // equality pins the shared literal.
    use rewritten_rust::zen::library::sections::space_routing::MOST_RECENT_SPACE;
    let route = get_empty_route(|| "U".to_string());
    assert_eq!(route.open_in, MOST_RECENT_SPACE);
    assert_eq!(route.reference, "");
    assert_eq!(route.match_type, "contains");
}
