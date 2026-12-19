// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `on_before_add_tab` —
// `src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs:95`
// (Q2347 — size 43): the addTab pre-router composing the two DONE
// sibling ports (should_skip_processing Q2366 + route_uri Q2369) and
// the win.gZenWorkspaces FFI lookup seam. Citation:
// ZenSpaceRoutingManager.sys.mjs:95 — the queue row Q2347 (own line,
// exact, no range). Pins from probe b392_probe.js P1-P13 (Node
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::space_routing::{
    on_before_add_tab, RouteRecord, SkipProcessingProbe, WorkspaceRouteTarget,
};
use std::cell::RefCell;

fn probe(
    skip_route: bool,
    pinned: bool,
    tab_group: bool,
    from_external: bool,
    startup_ready: bool,
) -> SkipProcessingProbe {
    SkipProcessingProbe {
        skip_route,
        pinned,
        tab_group,
        from_external,
        startup_ready,
    }
}

fn route(reference: &str, match_type: &str, open_in: &str) -> RouteRecord {
    RouteRecord {
        id: format!("id-{open_in}"),
        reference: reference.to_string(),
        open_in: open_in.to_string(),
        match_type: match_type.to_string(),
    }
}

// The no-op seam (the log_error tests use the collector below).
fn no_log(_msg: String) {}

// The FFI lookup witness: records the argument, answers the known map.
#[derive(Default)]
struct Lookup {
    calls: RefCell<Vec<String>>,
}

impl Lookup {
    fn get(&self, id: &str) -> Option<WorkspaceRouteTarget> {
        self.calls.borrow_mut().push(id.to_string());
        match id {
            "ws-github" => Some(WorkspaceRouteTarget {
                container_tab_id: 7,
                name: "GitHub".to_string(),
            }),
            "default-ext-id" => Some(WorkspaceRouteTarget {
                container_tab_id: 9,
                name: "External".to_string(),
            }),
            _ => None,
        }
    }
}

// P1/P2/P7 — the three skip reasons (skipped/restored/pinned) all
// ride the ALL-DEFAULTS early return BEFORE routeUri (the routes DO
// contain a matching route — the witness: the lookup never fires).
#[test]
fn unit_skip_branch_defaults() {
    let routes = vec![route("example", "contains", "ws-github")];
    let cases = [
        probe(true, false, false, false, true),
        probe(false, true, false, false, true),
        probe(false, false, true, false, true),
        probe(false, false, false, false, false),
    ];
    for p in cases {
        let lookup = Lookup::default();
        let result = on_before_add_tab(
            Some("visit example now"),
            p,
            &routes,
            "default-ext-id",
            no_log,
            |id| lookup.get(id),
        );
        assert!(!result.should_early_exit);
        assert_eq!(result.user_context_id, None);
        assert!(!result.is_route_found);
        assert_eq!(result.target_route, None);
        assert_eq!(result.target_workspace_name, None);
        assert!(lookup.calls.borrow().is_empty());
    }
}

// P4/P13 — the match + workspace FOUND: the three reads + the lookup
// argument = the route openIn id (NOT the uriString).
#[test]
fn unit_match_found_three_reads() {
    let lookup = Lookup::default();
    let routes = vec![route("github.com", "contains", "ws-github")];
    let result = on_before_add_tab(
        Some("visit github.com now"),
        probe(false, false, false, false, true),
        &routes,
        "default-ext-id",
        no_log,
        |id| lookup.get(id),
    );
    assert!(!result.should_early_exit);
    assert_eq!(result.user_context_id, Some(7));
    assert!(result.is_route_found);
    assert_eq!(result.target_route, Some("ws-github".to_string()));
    assert_eq!(result.target_workspace_name, Some("GitHub".to_string()));
    assert_eq!(*lookup.calls.borrow(), vec!["ws-github".to_string()]);
}

// P3 — the no-match + NOT external -> "most-recent-space" (the switch
// case breaks — the lookup NEVER fires).
#[test]
fn behavioral_no_match_recent_default() {
    let lookup = Lookup::default();
    let routes = vec![route("example", "contains", "ws-github")];
    let result = on_before_add_tab(
        Some("https://x.com"),
        probe(false, false, false, false, true),
        &routes,
        "default-ext-id",
        no_log,
        |id| lookup.get(id),
    );
    assert_eq!(result.target_route, Some("most-recent-space".to_string()));
    assert!(!result.is_route_found);
    assert_eq!(result.user_context_id, None);
    assert!(lookup.calls.borrow().is_empty());
}

// P6 — the no-match + external -> the DEFAULT EXTERNAL route rides
// the lookup (the FFI argument = the default value); found -> full.
#[test]
fn behavioral_external_default_lookup() {
    let lookup = Lookup::default();
    let routes = vec![route("example", "contains", "ws-github")];
    let result = on_before_add_tab(
        Some("https://x.com"),
        probe(false, false, false, true, true),
        &routes,
        "default-ext-id",
        no_log,
        |id| lookup.get(id),
    );
    assert_eq!(result.user_context_id, Some(9));
    assert!(result.is_route_found);
    assert_eq!(result.target_route, Some("default-ext-id".to_string()));
    assert_eq!(result.target_workspace_name, Some("External".to_string()));
    assert_eq!(*lookup.calls.borrow(), vec!["default-ext-id".to_string()]);
}

// P5 — the match + workspace MISSING (the seam answers None): the
// targetRoute STAYS set; the three reads stay default.
#[test]
fn edge_workspace_missing() {
    let lookup = Lookup::default();
    let routes = vec![route("github.com", "contains", "ghost-ws")];
    let result = on_before_add_tab(
        Some("visit github.com now"),
        probe(false, false, false, false, true),
        &routes,
        "default-ext-id",
        no_log,
        |id| lookup.get(id),
    );
    assert_eq!(result.target_route, Some("ghost-ws".to_string()));
    assert_eq!(result.user_context_id, None);
    assert!(!result.is_route_found);
    assert_eq!(result.target_workspace_name, None);
    assert_eq!(*lookup.calls.borrow(), vec!["ghost-ws".to_string()]);
}

// P9 — the uri None leg: the predicate gate-1 false for EVERY route
// -> the default branch (!external -> most-recent-space).
#[test]
fn edge_uri_none_default() {
    let lookup = Lookup::default();
    let routes = vec![route("example", "contains", "ws-github")];
    let result = on_before_add_tab(
        None,
        probe(false, false, false, false, true),
        &routes,
        "default-ext-id",
        no_log,
        |id| lookup.get(id),
    );
    assert_eq!(result.target_route, Some("most-recent-space".to_string()));
    assert!(lookup.calls.borrow().is_empty());
}

// P8 — the log_error THREADS through route_uri: route 1 invalid
// regex (logged) + route 2 contains match -> route 2's openIn.
#[test]
fn behavioral_threads_log_error() {
    let logs = RefCell::new(Vec::<String>::new());
    let lookup = Lookup::default();
    let routes = vec![
        route("[", "regex", "ws-a"),
        route("example", "contains", "ws-github"),
    ];
    let result = on_before_add_tab(
        Some("visit example now"),
        probe(false, false, false, false, true),
        &routes,
        "default-ext-id",
        |msg| logs.borrow_mut().push(msg),
        |id| lookup.get(id),
    );
    assert_eq!(result.target_route, Some("ws-github".to_string()));
    assert_eq!(logs.into_inner().len(), 1);
}

// Family chain (P10/P11): the equal-to route type matches through the
// loop (the normalization pair); the probe.from_external REUSE drives
// route_uri (matching route wins; no-match rides the default).
#[test]
fn family_chain_witness() {
    let lookup_a = Lookup::default();
    let routes_a = vec![route("github.com", "equal-to", "ws-github")];
    let result_a = on_before_add_tab(
        Some("https://www.GitHub.com/"),
        probe(false, false, false, false, true),
        &routes_a,
        "default-ext-id",
        no_log,
        |id| lookup_a.get(id),
    );
    assert_eq!(result_a.user_context_id, Some(7));
    let lookup_b = Lookup::default();
    let routes_b = vec![route("example", "contains", "ws-github")];
    let result_b = on_before_add_tab(
        Some("https://x.com"),
        probe(false, false, false, true, true),
        &routes_b,
        "default-ext-id",
        no_log,
        |id| lookup_b.get(id),
    );
    assert_eq!(result_b.target_route, Some("default-ext-id".to_string()));
}

// Purity: no hidden state and no mutation — repeated calls on the
// same input agree.
#[test]
fn purity_repeated_calls_stable() {
    let routes = vec![route("github.com", "contains", "ws-github")];
    let first = {
        let lookup = Lookup::default();
        on_before_add_tab(
            Some("visit github.com now"),
            probe(false, false, false, false, true),
            &routes,
            "default-ext-id",
            no_log,
            |id| lookup.get(id),
        )
    };
    for _ in 0..1000 {
        let lookup = Lookup::default();
        let result = on_before_add_tab(
            Some("visit github.com now"),
            probe(false, false, false, false, true),
            &routes,
            "default-ext-id",
            no_log,
            |id| lookup.get(id),
        );
        assert_eq!(result.user_context_id, first.user_context_id);
        assert_eq!(result.target_route, first.target_route);
        assert_eq!(result.target_workspace_name, first.target_workspace_name);
    }
}
