// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getRoute(id)` —
// `src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs:735`
// (Q2375 — size 7): the findIndex lookup + the structuredClone of
// the found element. Citation: ZenSpaceRoutingManager.sys.mjs:735 —
// the queue row Q2375 (own line, exact, no range). Pins from probe
// b342_probe.js GR1-GR7 (Node host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::space_routing::routing_ops::{get_route, RouteRecord};

fn record(id: &str, reference: &str) -> RouteRecord {
    RouteRecord {
        id: id.to_string(),
        reference: reference.to_string(),
        open_in: "most-recent-space".to_string(),
        match_type: "contains".to_string(),
    }
}

fn sample_routes() -> Vec<RouteRecord> {
    vec![
        record("r1", "ref1"),
        record("r2", "ref2"),
        record("r1", "dup-first"),
    ]
}

/// The IN-TEST reference — the find-first + clone model (the JS
/// findIndex + structuredClone; the original list stays intact).
fn ref_get_route(id: &str, routes: &[RouteRecord]) -> Option<RouteRecord> {
    for route in routes {
        if route.id == id {
            return Some(route.clone());
        }
    }
    None
}

#[test]
fn unit_main_behavior() {
    // GR1: found — the element rides back deep-equal.
    let routes = sample_routes();
    let found = get_route("r2", &routes);
    assert_eq!(found, Some(sample_routes()[1].clone()));
}

#[test]
fn unit_absent_id() {
    // GR2: the absent id — None (the JS null — the idx === -1 guard).
    let routes = sample_routes();
    assert_eq!(get_route("zzz", &routes), None);
}

#[test]
fn edge_empty_list() {
    // GR3: the empty list — None.
    assert_eq!(get_route("r1", &[]), None);
}

#[test]
fn edge_original_intact() {
    // GR4: the ORIGINAL list is UNTOUCHED (the structuredClone
    // semantics — the borrow keeps the source intact; the JS
    // #file.data.routes original survives).
    let routes = sample_routes();
    let _ = get_route("r1", &routes);
    assert_eq!(routes.len(), 3);
    assert_eq!(routes[0].reference, "ref1");
    assert_eq!(routes[2].reference, "dup-first");
}

#[test]
fn edge_strict_equality() {
    // GR5: the STRICT === — the case-sensitive String equality
    // ("R1" never matches "r1").
    let routes = sample_routes();
    assert_eq!(get_route("R1", &routes), None);
    assert_eq!(
        get_route("r1", &routes).map(|r| r.reference),
        Some("ref1".to_string())
    );
}

#[test]
fn edge_first_match_wins() {
    // GR6: findIndex semantics — the FIRST match wins (duplicate ids;
    // "r1" appears twice — the first element's reference is "ref1").
    let routes = sample_routes();
    assert_eq!(
        get_route("r1", &routes).map(|r| r.reference),
        Some("ref1".to_string())
    );
}

#[test]
fn behavioral_domain_reference() {
    // The reference model vs the port across the lookup domain.
    let routes = sample_routes();
    for id in ["r1", "r2", "R1", "zzz", "", "ref1"] {
        assert_eq!(
            get_route(id, &routes),
            ref_get_route(id, &routes),
            "id {:?}",
            id
        );
    }
}

#[test]
fn purity_1000_calls() {
    // GR7: x1000 — deterministic.
    let routes = sample_routes();
    for _ in 0..1000 {
        let found = get_route("r2", &routes);
        assert_eq!(found.map(|r| r.id), Some("r2".to_string()));
        assert_eq!(get_route("zzz", &routes), None);
    }
}
