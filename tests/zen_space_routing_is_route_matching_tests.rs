// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `is_route_matching` —
// `src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs:629`
// (Q2370 — size 42): the route-matching predicate (contains /
// equal-to / regex legs + the log_error seam). Citation:
// ZenSpaceRoutingManager.sys.mjs:629 — the queue row Q2370 (own
// line, exact, no range). Pins from probe b391_probe.js P1-P20
// (Node host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::space_routing::{is_route_matching, route_uri, RouteRecord};
use std::cell::RefCell;

fn run_is_route_matching(
    uri_string: Option<&str>,
    route: Option<&RouteRecord>,
    log_error: impl Fn(String),
) -> bool {
    is_route_matching(uri_string, route, log_error)
}

fn route(reference: &str, match_type: &str, open_in: &str) -> RouteRecord {
    RouteRecord {
        id: format!("id-{open_in}"),
        reference: reference.to_string(),
        open_in: open_in.to_string(),
        match_type: match_type.to_string(),
    }
}

// The no-op seam (the regex-invalid tests use the collector below).
fn no_log(_msg: String) {}

// P1/P20 — the gate-1 None legs: the missing route and the missing
// uri both answer false.
#[test]
fn unit_gate_none_legs() {
    let r = route("example", "contains", "space-a");
    assert!(!run_is_route_matching(None, Some(&r), no_log));
    assert!(!run_is_route_matching(Some("https://x.com"), None, no_log));
}

// P2/P3 — the empty-after-trim reference gate ("" and "   ").
#[test]
fn unit_empty_reference_gate() {
    let empty = route("", "contains", "space-a");
    assert!(!run_is_route_matching(
        Some("https://x.com"),
        Some(&empty),
        no_log
    ));
    let blanks = route("   ", "contains", "space-a");
    assert!(!run_is_route_matching(
        Some("https://x.com"),
        Some(&blanks),
        no_log
    ));
}

// P4/P5 — the contains leg: the lowercased pair matches
// case-insensitively; the no-match answers false.
#[test]
fn unit_contains_leg() {
    let r = route("example", "contains", "space-a");
    assert!(run_is_route_matching(
        Some("HTTPS://Example.COM/Path"),
        Some(&r),
        no_log
    ));
    assert!(!run_is_route_matching(
        Some("https://x.com"),
        Some(&r),
        no_log
    ));
}

// P6/P7/P17 — the equal-to leg: normalize_url on BOTH sides
// (protocol + www + trailing-slash strips); the pin P17 lowercases
// the uri BEFORE the normalize.
#[test]
fn behavioral_equal_to_leg() {
    let r = route("example.com", "equal-to", "space-a");
    assert!(run_is_route_matching(
        Some("https://www.example.com/"),
        Some(&r),
        no_log
    ));
    let other = route("example.com", "equal-to", "space-a");
    assert!(!run_is_route_matching(
        Some("https://other.com"),
        Some(&other),
        no_log
    ));
    let slashed = route("example.com/", "equal-to", "space-a");
    assert!(run_is_route_matching(
        Some("HTTPS://WWW.Example.com"),
        Some(&slashed),
        no_log
    ));
}

// P8/P10/P18 — the regex leg: the "i" flag substring match; the
// dot wildcard; the original-uri subject (case-neutralized under
// "i" — RECORDED).
#[test]
fn behavioral_regex_leg() {
    let simple = route("example", "regex", "space-a");
    assert!(run_is_route_matching(
        Some("EXAMPLE.com"),
        Some(&simple),
        no_log
    ));
    let mixed = route("Example", "regex", "space-a");
    assert!(run_is_route_matching(
        Some("my EXAMPLE page"),
        Some(&mixed),
        no_log
    ));
    let wildcard = route("a.c", "regex", "space-a");
    assert!(run_is_route_matching(Some("abc"), Some(&wildcard), no_log));
}

// P9 — the INVALID regex: the catch leg fires log_error (prefix +
// reference VERBATIM) and answers false.
#[test]
fn edge_regex_invalid_logs() {
    let logs = RefCell::new(Vec::<String>::new());
    let bad = route("[", "regex", "space-a");
    let result = run_is_route_matching(Some("https://x.com"), Some(&bad), |msg| {
        logs.borrow_mut().push(msg)
    });
    assert!(!result);
    let collected = logs.into_inner();
    assert_eq!(collected.len(), 1);
    assert_eq!(
        collected[0],
        "[ZenSpaceRouting] Failed to resolve regular expression: ["
    );
}

// P11/P12 — the unknown and the missing matchType fall through the
// switch (false; the carrier cannot express a MISSING member — the
// empty string rides in its place, the fall-through identical).
#[test]
fn edge_unknown_match_type() {
    let unknown = route("x", "starts-with", "space-a");
    assert!(!run_is_route_matching(
        Some("https://x.com"),
        Some(&unknown),
        no_log
    ));
    let missing = RouteRecord {
        id: "i".to_string(),
        reference: "x".to_string(),
        open_in: "space-a".to_string(),
        match_type: String::new(),
    };
    assert!(!run_is_route_matching(
        Some("https://x.com"),
        Some(&missing),
        no_log
    ));
}

// CHAIN-WITNESS (family): the predicate output drives the route_uri
// loop (the :607 call-site contract, name-only) — the pair closes
// end to end (a regex-invalid route logs AND the next route matches).
#[test]
fn family_pair_chains_route_uri() {
    let logs = RefCell::new(Vec::<String>::new());
    let routes = vec![
        route("[", "regex", "space-a"),
        route("example", "contains", "space-b"),
    ];
    let result = route_uri(
        Some("visit example now"),
        &routes,
        false,
        "default-x",
        |msg| logs.borrow_mut().push(msg),
    );
    assert_eq!(result, "space-b");
    assert_eq!(logs.into_inner().len(), 1);
}

// Purity: no hidden state and no mutation — repeated calls on the
// same input agree.
#[test]
fn purity_repeated_calls_stable() {
    let r = route("EXAMPLE", "regex", "space-a");
    let first = run_is_route_matching(Some("my example page"), Some(&r), no_log);
    for _ in 0..1000 {
        assert_eq!(
            run_is_route_matching(Some("my example page"), Some(&r), no_log),
            first
        );
    }
}
