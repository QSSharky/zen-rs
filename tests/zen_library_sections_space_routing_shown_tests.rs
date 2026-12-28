// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get #shown()` —
// src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:487-498
// (Q1710 — size 11, SYNC, PRIVATE getter): the search filter — query
// toLowerCase once; empty query -> the ORIGINAL routes (identity-ветка —
// Rust-копия записана как квирк); иначе filter: reference.toLowerCase()
// contains query OR spaceName(openIn).toLowerCase() contains query (in-
// module нога space_name Q1662 DONE). Pins from probe b266_probe.js
// G22-G28. FAMILY: the B266 render six-pack; carrier RoutingRouteParts —
// host-extract (B043 Route без open_in).
use rewritten_rust::zen::library::sections::space_routing::{
    shown, RoutingRouteParts, RoutingSpaceParts,
};

fn routes() -> Vec<RoutingRouteParts> {
    vec![
        RoutingRouteParts {
            id: "r1".to_string(),
            match_type: "contains".to_string(),
            open_in: "sp-a".to_string(),
            reference: "github.com".to_string(),
        },
        RoutingRouteParts {
            id: "r2".to_string(),
            match_type: "contains".to_string(),
            open_in: "sp-b".to_string(),
            reference: "example.org".to_string(),
        },
        RoutingRouteParts {
            id: "r3".to_string(),
            match_type: "contains".to_string(),
            open_in: "sp-x".to_string(), // неизвестный space — нога spaceName "" (без краша)
            reference: "docs.rs".to_string(),
        },
    ]
}

fn spaces() -> Vec<RoutingSpaceParts> {
    vec![
        RoutingSpaceParts {
            uuid: "sp-a".to_string(),
            name: Some("Alpha".to_string()),
        },
        RoutingSpaceParts {
            uuid: "sp-b".to_string(),
            name: Some("Beta".to_string()),
        },
    ]
}

#[test]
fn pin_empty_query_all_routes() {
    // Наблюдение: :489-491 — !query (пустая строка FALSY) -> return this.routes (все).
    let r = shown("", &routes(), &spaces());
    assert_eq!(r.len(), 3);
    assert_eq!(r[0].id, "r1");
}

#[test]
fn pin_reference_leg_match() {
    // Наблюдение: :494 — route.reference.toLowerCase().includes(query): «git» -> r1.
    let r = shown("git", &routes(), &spaces());
    assert_eq!(
        r.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(),
        vec!["r1"]
    );
}

#[test]
fn pin_space_name_leg_match() {
    // Наблюдение: :495 — #spaceName(route.openIn).toLowerCase().includes(query): «beta» -> r2.
    let r = shown("beta", &routes(), &spaces());
    assert_eq!(
        r.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(),
        vec!["r2"]
    );
}

#[test]
fn pin_case_insensitive_both_sides() {
    // Наблюдение: :488 — query toLowerCase + reference toLowerCase: «GITHUB» -> r1.
    let r = shown("GITHUB", &routes(), &spaces());
    assert_eq!(
        r.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(),
        vec!["r1"]
    );
}

#[test]
fn pin_no_match_empty() {
    // Наблюдение: :493-496 — ни одна нога не сматчила -> пустой Vec.
    let r = shown("zzz", &routes(), &spaces());
    assert!(r.is_empty());
}

#[test]
fn pin_unknown_open_in_space_name_empty_no_crash() {
    // Наблюдение: :495 — openIn «sp-x» не найден -> space_name "" (Q1662 ??-нога) -> «docs» -> r3.
    let r = shown("docs", &routes(), &spaces());
    assert_eq!(
        r.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(),
        vec!["r3"]
    );
}

#[test]
fn pin_or_both_legs_across_routes() {
    // Наблюдение: :494-495 — OR двух ног: «b» -> r1 (reference «github.com») + r2 (space «Beta»).
    let r = shown("b", &routes(), &spaces());
    assert_eq!(
        r.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(),
        vec!["r1", "r2"]
    );
}
