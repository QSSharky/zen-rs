// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The ROUTING family wirings — INTEGRATION-128 (the
//! ZenSpaceRoutingManager.sys.mjs family, slice 1 — the «routing
//! decisions» cluster: the external-URI getter Q2360 + the
//! predicate four Q2363/Q2364/Q2365/Q2366 + the route resolver
//! pair Q2369/Q2370 + the URL normalizer Q2371 + the library
//! toggle opener Q2372 + the route-record pair Q2373/Q2375 —
//! ELEVEN DONE ports, the fifty-seven trace cells).
//!
//! The family scout (the entry carries it): the largest UNTRACED
//! queue family (25 DONE rows Q2345..Q2382 — the js_origin census
//! closed every larger family). The SIX deferred rows (the b98
//! stub precedent — «отложено с записью», NO cell rides them):
//! Q2374 getAllRoutes + Q2376 updateRoute + Q2377 createNewRoute +
//! Q2379 getDefaultExternalRoute + Q2380 setDefaultExternalRoute +
//! Q2382 saveRoutes — the lib.rs SCAFFOLDING MOCKS (the P4
//! space-routing decision 2026-12-16: the mock stays LEFT UNTOUCHED
//! — the outdated 3-field Route struct WITHOUT openIn; the FAITHFUL
//! JS semantics ride the routing_ops.rs ports as the host-extracted
//! seam params of route_uri). Q2381 addRouteForSelected rides
//! slice 2 (the FAITHFUL port exists — route_for_selected.rs; the
//! queue attribution to the lib.rs:62 partial mock is the P4
//! record — recorded only, the queue is tool-managed).
//!
//! Slice 2 (b129): the callbacks cluster Q2345/Q2346/Q2347/
//! Q2350/Q2351/Q2352/Q2353 + addRouteForSelected Q2381.
//!
//! The leg conventions (the b102-b127 house style — colon-joined,
//! flattened; EVERY seam call rides a leg, and the leg carries what
//! the port ACTUALLY passed — the VERBATIM literal pin):
//! - is_displaying_workspace rides the FIVE window-state reads in
//!   the &&-chain order: closed:{win} -> toolbar_visible:{win} ->
//!   startup_ready:{win} -> workspace_enabled:{win} ->
//!   active_workspace:{win} (the chain short-circuits
//!   operand-for-operand — the seams ride ONLY the reached ones);
//! - route_uri / is_route_matching ride log_error:{message} (the
//!   INVALID-regex catch — the VERBATIM console.error prefix, the
//!   B352 precedent);
//! - open_space_routing_settings rides toggle:{VERBATIM-arg} (the
//!   "space-routing" literal — the ?. branch fires ONLY when the
//!   element was found);
//! - get_empty_route rides random_uuid (the zero-argument
//!   generation seam — the name alone, the host-conducted uuid
//!   flows back).
//!
//! The QUIRK class (recorded, NOT fixed):
//! - is_space_route: the TWO VERBATIM constants (:16-17); the
//!   empty string IS a space route;
//! - is_displaying_workspace: the SIX-operand chain — the None folds
//!   (unwrap_or(false)) and the falsy flags answer the SAME false;
//!   the DIRECT activeWorkspace access (no ?.) is guarded by the
//!   enabled operand (probe Q8);
//! - should_use_route_container: the `?? 0` coalescing — null
//!   becomes 0 and 0 === 0 CAN match the source container (probe
//!   U4/U5); the ! leg folds the ABSENT workspaces object AND the
//!   false flag into the SAME false (probe U7/U8);
//! - should_skip_processing: the CODE returns the STRING "none"
//!   NEVER null (the JSDoc :529 says null — the FINDINGS record);
//!   the startup leg KEEPS external links routing (:536-538);
//! - is_route_matching: the regex arm tests the ORIGINAL uriString
//!   subject (the "i" flag carries the case — gh-15835) while
//!   contains/equal-to ride the lowercased uri; the INVALID regex
//!   logs AND falls through false (probe P9); the unknown
//!   matchType falls through the switch;
//! - normalize_url: the TRIM language divergence (U+FEFF/U+0085 —
//!   RECORDED, the scenarios stay ASCII); EXACTLY ONE trailing
//!   slash; the remainder keeps its case (probe NU3);
//! - get_empty_route: the host-conducted generation — the port
//!   performs NO transform (the B237 Draft precedent).
//!
//! The witnesses: the NINETEEN port-phase test bins (tests/
//! zen_space_routing_*_tests.rs — 155 test pins) + the python
//! trace generator (the INDEPENDENT replica of the JS semantics —
//! the expectations; the probe-and-generator cross-check, the b125
//! form). The mirror probes (b315/b342/b351/b391 — the JS probe
//! files, the FINDINGS record) ride the mirror docs, NOT the repo.
// ================================================================

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::space_routing::{
    get_empty_route, get_route, is_displaying_workspace, is_route_matching, is_space_route,
    normalize_url, open_space_routing_settings, route_uri, should_skip_processing,
    should_use_route_container, takes_external_uris_without_window, RouteRecord,
    SkipProcessingProbe, UserContextIdState, WorkspacesProbe,
};
use serde_json::{json, Value};
use std::cell::RefCell;
use std::rc::Rc;

/// The string fact read (the panic form — the trace carries it).
fn f_str(call: &Value, key: &str) -> String {
    call.get(key)
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("the trace carries the string fact {key}"))
        .to_string()
}

fn f_bool(call: &Value, key: &str) -> bool {
    call[key]
        .as_bool()
        .unwrap_or_else(|| panic!("the trace carries the bool fact {key}"))
}

/// The Option<u64> read (null OR absent -> None — the window handle
/// mirror: the falsy-window leg short-circuits the chain).
fn f_opt_u64(call: &Value, key: &str) -> Option<u64> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_u64()
                .unwrap_or_else(|| panic!("the trace carries the optional u64 {key}")),
        ),
    }
}

/// The Option<String> read (null OR absent -> None — the uri /
/// active-workspace mirrors; the host supplies the facts).
fn f_opt_str(call: &Value, key: &str) -> Option<String> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_str()
                .unwrap_or_else(|| panic!("the trace carries the optional string {key}"))
                .to_string(),
        ),
    }
}

/// The Option<bool> read (null OR absent -> None — the window-state
/// seams: the absent toolbar / startup / workspaces reads).
fn f_opt_bool(call: &Value, key: &str) -> Option<bool> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_bool()
                .unwrap_or_else(|| panic!("the trace carries the optional bool {key}")),
        ),
    }
}

/// The Option<i64> read (null OR absent -> None — the container-id
/// mirror: the `?? 0` coalescing domain).
fn f_opt_i64(call: &Value, key: &str) -> Option<i64> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_i64()
                .unwrap_or_else(|| panic!("the trace carries the optional i64 {key}")),
        ),
    }
}

/// The userContextId tri-state read (the AdBlockerState string
/// precedent — the trace carries "undefined" / "null" OR the
/// container NUMBER; the JSON null converges with the "null"
/// marker).
fn f_user_context_id(call: &Value) -> UserContextIdState {
    match &call["user_context_id"] {
        Value::String(s) if s == "undefined" => UserContextIdState::Undefined,
        Value::String(s) if s == "null" => UserContextIdState::Null,
        Value::Null => UserContextIdState::Null,
        v => UserContextIdState::Number(v.as_i64().unwrap_or_else(|| {
            panic!("the trace carries the container id or the undefined/null marker")
        })),
    }
}

/// One route-record read (the snake_case trace keys — the
/// clone_engine house convention).
fn f_route_record(value: &Value) -> RouteRecord {
    RouteRecord {
        id: value["id"]
            .as_str()
            .unwrap_or_else(|| panic!("the trace carries the route id"))
            .to_string(),
        reference: value["reference"]
            .as_str()
            .unwrap_or_else(|| panic!("the trace carries the route reference"))
            .to_string(),
        open_in: value["open_in"]
            .as_str()
            .unwrap_or_else(|| panic!("the trace carries the route open_in"))
            .to_string(),
        match_type: value["match_type"]
            .as_str()
            .unwrap_or_else(|| panic!("the trace carries the route match_type"))
            .to_string(),
    }
}

/// The routes-array read (the route_uri / get_route mirrors).
fn f_route_records(call: &Value, key: &str) -> Vec<RouteRecord> {
    call[key]
        .as_array()
        .unwrap_or_else(|| panic!("the trace carries the routes array {key}"))
        .iter()
        .map(f_route_record)
        .collect()
}

/// One route record in the trace RESULT shape (the snake_case keys).
fn route_record_json(record: &RouteRecord) -> Value {
    json!({
        "id": record.id,
        "reference": record.reference,
        "open_in": record.open_in,
        "match_type": record.match_type,
    })
}

fn legs_empty() -> Vec<String> {
    Vec::new()
}

/// The Q2360 takesExternalUrisWithoutWindow wiring — the external-URI
/// getter (the CONSTANT-TRUE body :426-428 — the port mirrors the
/// getter VERBATIM; the consumer: the browser external-URI flow
/// hands the window-less URIs over).
pub(in crate::host::equivalence) fn wire_routing_takes_external(spec: &TraceSpec) -> Verdict {
    let result = takes_external_uris_without_window();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(result)),
        compare_legs(spec.expected.legs.as_ref(), &legs_empty()),
    ]))
}

/// The Q2363 isSpaceRoute wiring — the route-classifier predicate
/// (the TWO VERBATIM constants :16-17 answer false; ANY other
/// string — INCLUDING the empty one — names a space).
pub(in crate::host::equivalence) fn wire_routing_is_space_route(spec: &TraceSpec) -> Verdict {
    let route = f_str(&spec.call, "route");
    let result = is_space_route(&route);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(result)),
        compare_legs(spec.expected.legs.as_ref(), &legs_empty()),
    ]))
}

/// The Q2364 isDisplayingWorkspace wiring — the window-destination
/// checker (the SIX-operand &&-chain: the falsy window short-circuits
/// EVERYTHING; the None folds (unwrap_or(false)) and the falsy flags
/// answer the SAME false; the DIRECT activeWorkspace access is
/// guarded by the enabled operand — the seams ride the chain in
/// order, ONLY the reached ones).
pub(in crate::host::equivalence) fn wire_routing_is_displaying_workspace(
    spec: &TraceSpec,
) -> Verdict {
    let win = f_opt_u64(&spec.call, "win");
    let closed_fact = f_bool(&spec.call, "closed");
    let toolbar_visible = f_opt_bool(&spec.call, "toolbar_visible");
    let startup_ready = f_opt_bool(&spec.call, "startup_ready");
    let workspace_enabled = f_opt_bool(&spec.call, "workspace_enabled");
    let active_workspace = f_opt_str(&spec.call, "active_workspace");
    let workspace_id = f_str(&spec.call, "workspace_id");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let result = is_displaying_workspace(
        win,
        {
            let l = legs.clone();
            move |h: u64| {
                l.borrow_mut().push(format!("closed:{h}"));
                closed_fact
            }
        },
        {
            let l = legs.clone();
            move |h: u64| {
                l.borrow_mut().push(format!("toolbar_visible:{h}"));
                toolbar_visible
            }
        },
        {
            let l = legs.clone();
            move |h: u64| {
                l.borrow_mut().push(format!("startup_ready:{h}"));
                startup_ready
            }
        },
        {
            let l = legs.clone();
            move |h: u64| {
                l.borrow_mut().push(format!("workspace_enabled:{h}"));
                workspace_enabled
            }
        },
        {
            let l = legs.clone();
            move |h: u64| {
                l.borrow_mut().push(format!("active_workspace:{h}"));
                active_workspace
            }
        },
        &workspace_id,
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2365 shouldUseRouteContainer wiring — the container-choice
/// predicate (leg 1: the UNDEFINED userContextId OR the external link
/// WINS for ANY workspaces state; the ! leg folds the absent
/// workspaces object AND the false flag; the `?? 0` coalescing turns
/// null into 0 — and 0 === 0 CAN match the source container).
pub(in crate::host::equivalence) fn wire_routing_should_use_route_container(
    spec: &TraceSpec,
) -> Verdict {
    let user_context_id = f_user_context_id(&spec.call);
    let from_external = f_bool(&spec.call, "from_external");
    let workspaces = WorkspacesProbe {
        workspaces_enabled: f_opt_bool(&spec.call, "workspaces_enabled"),
        source_container_id: f_opt_i64(&spec.call, "source_container_id"),
    };
    let result = should_use_route_container(user_context_id, from_external, workspaces);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(result)),
        compare_legs(spec.expected.legs.as_ref(), &legs_empty()),
    ]))
}

/// The Q2366 shouldSkipProcessing wiring — the skip classifier (the
/// opt-out flags win the leg ORDER; the startup leg KEEPS external
/// links routing; the CODE answers the STRING "none" — NEVER null
/// the JSDoc claims — the FINDINGS record).
pub(in crate::host::equivalence) fn wire_routing_should_skip_processing(
    spec: &TraceSpec,
) -> Verdict {
    let options = SkipProcessingProbe {
        skip_route: f_bool(&spec.call, "skip_route"),
        pinned: f_bool(&spec.call, "pinned"),
        tab_group: f_bool(&spec.call, "tab_group"),
        from_external: f_bool(&spec.call, "from_external"),
        startup_ready: f_bool(&spec.call, "startup_ready"),
    };
    let result = should_skip_processing(options);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(result)),
        compare_legs(spec.expected.legs.as_ref(), &legs_empty()),
    ]))
}

/// The Q2369 routeUri wiring — the routing resolver (the
/// FIRST-match-wins loop over the routes; the external default leg;
/// the VERBATIM "most-recent-space" fallback; the log_error seam
/// threads through the loop into is_route_matching — the loop logs
/// AND continues, probe P19).
pub(in crate::host::equivalence) fn wire_routing_route_uri(spec: &TraceSpec) -> Verdict {
    let uri_string = f_opt_str(&spec.call, "uri");
    let routes = f_route_records(&spec.call, "routes");
    let from_external = f_bool(&spec.call, "from_external");
    let default_external_route = f_str(&spec.call, "default_external_route");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let result = route_uri(
        uri_string.as_deref(),
        &routes,
        from_external,
        &default_external_route,
        {
            let l = legs.clone();
            move |message: String| {
                l.borrow_mut().push(format!("log_error:{message}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2370 isRouteMatching wiring — the rule-matcher (the gate-1
/// typeof pair; the empty-after-trim reference gate; contains /
/// equal-to ride the lowercased uri; the regex arm tests the
/// ORIGINAL uriString subject with the "i" flag; the INVALID regex
/// logs AND falls through false).
pub(in crate::host::equivalence) fn wire_routing_is_route_matching(spec: &TraceSpec) -> Verdict {
    let uri_string = f_opt_str(&spec.call, "uri");
    let route = match spec.call.get("route") {
        None | Some(Value::Null) => None,
        Some(v) => Some(f_route_record(v)),
    };
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let result = is_route_matching(uri_string.as_deref(), route.as_ref(), {
        let l = legs.clone();
        move |message: String| {
            l.borrow_mut().push(format!("log_error:{message}"));
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2371 normalizeURL wiring — the URL normalizer (the falsy
/// pair answers the VERBATIM empty string; trim; the TWO anchored
/// case-insensitive replaces; EXACTLY ONE trailing slash; the
/// remainder keeps its case — the TRIM language divergence RECORDED,
/// the scenarios stay ASCII).
pub(in crate::host::equivalence) fn wire_routing_normalize_url(spec: &TraceSpec) -> Verdict {
    let uri_string = f_opt_str(&spec.call, "uri");
    let result = normalize_url(uri_string.as_deref());
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(result)),
        compare_legs(spec.expected.legs.as_ref(), &legs_empty()),
    ]))
}

/// The Q2372 openSpaceRoutingSettings wiring — the library-toggle
/// opener (the ?. branch: the toggle fires ONLY when the element was
/// found — the VERBATIM "space-routing" argument rides the leg).
pub(in crate::host::equivalence) fn wire_routing_open_space_routing_settings(
    spec: &TraceSpec,
) -> Verdict {
    let element_found = f_bool(&spec.call, "element_found");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let toggle = if element_found {
        Some({
            let l = legs.clone();
            move |arg: &str| {
                l.borrow_mut().push(format!("toggle:{arg}"));
            }
        })
    } else {
        None
    };
    open_space_routing_settings(toggle);
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2373 getEmptyRoute wiring — the empty-route factory (the
/// host-conducted generation: the uuid rides the seam VERBATIM —
/// the port performs NO transform; the THREE VERBATIM literals).
pub(in crate::host::equivalence) fn wire_routing_get_empty_route(spec: &TraceSpec) -> Verdict {
    let uuid = f_str(&spec.call, "uuid");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let record = get_empty_route({
        let l = legs.clone();
        let uuid_clone = uuid.clone();
        move || {
            l.borrow_mut().push("random_uuid".to_string());
            uuid_clone
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, route_record_json(&record)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2375 getRoute wiring — the route lookup (the FIRST match by
/// id — the -1 guard answers null; the clone keeps the list intact —
/// the result rides the full record shape).
pub(in crate::host::equivalence) fn wire_routing_get_route(spec: &TraceSpec) -> Verdict {
    let id = f_str(&spec.call, "id");
    let routes = f_route_records(&spec.call, "routes");
    let result = match get_route(&id, &routes) {
        Some(record) => route_record_json(&record),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs_empty()),
    ]))
}
