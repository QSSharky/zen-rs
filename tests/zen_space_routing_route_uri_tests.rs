// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `route_uri` —
// `src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs:601`
// (Q2369 — size 20): the routing resolver (the FIRST-match-wins loop
// over the host-extracted routes + the external/recent defaults).
// Citation: ZenSpaceRoutingManager.sys.mjs:601 — the queue row
// Q2369 (own line, exact, no range). Pins from probe b391_probe.js
// P13-P20 (Node host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::space_routing::{route_uri, RouteRecord};
use std::cell::RefCell;

fn run_route_uri(
    uri_string: Option<&str>,
    routes: &[RouteRecord],
    from_external: bool,
    default_external_route: &str,
    log_error: impl Fn(String),
) -> String {
    route_uri(
        uri_string,
        routes,
        from_external,
        default_external_route,
        log_error,
    )
}

fn route(reference: &str, match_type: &str, open_in: &str) -> RouteRecord {
    RouteRecord {
        id: format!("id-{open_in}"),
        reference: reference.to_string(),
        open_in: open_in.to_string(),
        match_type: match_type.to_string(),
    }
}

// The no-op seam.
fn no_log(_msg: String) {}

// P13 — the FIRST-match-wins loop (the routes order decides).
#[test]
fn unit_first_match_wins() {
    let routes = vec![
        route("example", "contains", "space-a"),
        route("example", "contains", "space-b"),
    ];
    assert_eq!(
        run_route_uri(
            Some("visit example now"),
            &routes,
            false,
            "default-x",
            no_log
        ),
        "space-a"
    );
}

// P16 — the match returns the openIn value.
#[test]
fn unit_match_returns_open_in() {
    let routes = vec![route("example", "contains", "space-a")];
    assert_eq!(
        run_route_uri(
            Some("visit example now"),
            &routes,
            false,
            "default-x",
            no_log
        ),
        "space-a"
    );
}

// P14 — the no-match + from_external -> the host-extracted default.
#[test]
fn behavioral_external_default() {
    let routes = vec![route("example", "contains", "space-a")];
    assert_eq!(
        run_route_uri(Some("https://x.com"), &routes, true, "default-x", no_log),
        "default-x"
    );
}

// P15 — the no-match + NOT external -> the VERBATIM constant.
#[test]
fn behavioral_recent_default() {
    let routes = vec![route("example", "contains", "space-a")];
    assert_eq!(
        run_route_uri(Some("https://x.com"), &routes, false, "default-x", no_log),
        "most-recent-space"
    );
}

// P20 — the uri None leg (the caller :301 «uri?.spec» undefined):
// the predicate gate-1 false for every route -> the default branch.
#[test]
fn edge_uri_none_default() {
    let routes = vec![route("example", "contains", "space-a")];
    assert_eq!(
        run_route_uri(None, &routes, false, "default-x", no_log),
        "most-recent-space"
    );
    assert_eq!(
        run_route_uri(None, &routes, true, "default-x", no_log),
        "default-x"
    );
}

// P19 — the seam THREADS through the loop: the invalid regex logs
// AND the next route matches (the Fn-not-FnOnce shape).
#[test]
fn behavioral_threads_log_error() {
    let logs = RefCell::new(Vec::<String>::new());
    let routes = vec![
        route("[", "regex", "space-a"),
        route("example", "contains", "space-b"),
    ];
    let result = run_route_uri(
        Some("visit example now"),
        &routes,
        false,
        "default-x",
        |msg| logs.borrow_mut().push(msg),
    );
    assert_eq!(result, "space-b");
    let collected = logs.into_inner();
    assert_eq!(collected.len(), 1);
    assert_eq!(
        collected[0],
        "[ZenSpaceRouting] Failed to resolve regular expression: ["
    );
}

// Family: the shared normalize — the equal-to leg of the predicate
// (via the loop) normalizes BOTH sides identically (the protocol +
// www + trailing-slash strips ride ONE definition).
#[test]
fn family_shared_normalize_via_loop() {
    let routes = vec![route("example.com/", "equal-to", "space-a")];
    assert_eq!(
        run_route_uri(
            Some("HTTPS://WWW.Example.com"),
            &routes,
            false,
            "default-x",
            no_log
        ),
        "space-a"
    );
}

// Purity: no hidden state and no mutation — repeated calls on the
// same input agree.
#[test]
fn purity_repeated_calls_stable() {
    let routes = vec![
        route("[", "regex", "space-a"),
        route("example", "contains", "space-b"),
    ];
    let first = run_route_uri(
        Some("visit example now"),
        &routes,
        false,
        "default-x",
        no_log,
    );
    for _ in 0..1000 {
        assert_eq!(
            run_route_uri(
                Some("visit example now"),
                &routes,
                false,
                "default-x",
                no_log
            ),
            first
        );
    }
}
