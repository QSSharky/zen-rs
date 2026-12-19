// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room units under test: `shouldUseRouteContainer` —
// `src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs:509-522`
// (Q2365 — size 14, the ZenSpaceRoutingManager «tab routing
// decisions» pair). Citation: ZenSpaceRoutingManager.sys.mjs:509 —
// the queue row Q2365 (own line, exact — the B348 self-citation
// discipline: the sibling is_space_route/is_displaying_workspace
// cited by name/Q-id only). Pins from probe b351_probe.js U1-U9
// (Node v24 host-language reimplementation; NOT original-code
// runs). The run_ helper repeats the port signature
// argument-for-argument (the B270 class).
use rewritten_rust::zen::space_routing::routing_predicates::{
    should_use_route_container, UserContextIdState, WorkspacesProbe,
};

fn run_should_use_route_container(
    user_context_id: UserContextIdState,
    from_external: bool,
    workspaces: WorkspacesProbe,
) -> bool {
    should_use_route_container(user_context_id, from_external, workspaces)
}

// --- fixtures (host-extract shapes) ---

fn workspaces(enabled: Option<bool>, source: Option<i64>) -> WorkspacesProbe {
    WorkspacesProbe {
        workspaces_enabled: enabled,
        source_container_id: source,
    }
}

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_undefined_takes_route_container() {
    // U1: the undefined state — leg 1 answers true REGARDLESS of
    // the workspaces state (the upstream container-flow tests pass
    // undefined EXPLICITLY — probe U1).
    assert!(run_should_use_route_container(
        UserContextIdState::Undefined,
        false,
        workspaces(Some(true), Some(7))
    ));
    assert!(run_should_use_route_container(
        UserContextIdState::Undefined,
        false,
        workspaces(None, None)
    ));
}

#[test]
fn unit_matching_container_true() {
    // U2: Number equal to the source container — true.
    assert!(run_should_use_route_container(
        UserContextIdState::Number(7),
        false,
        workspaces(Some(true), Some(7))
    ));
}

#[test]
fn unit_mismatched_container_false() {
    // U3: Number NOT equal — false.
    assert!(!run_should_use_route_container(
        UserContextIdState::Number(3),
        false,
        workspaces(Some(true), Some(7))
    ));
}

#[test]
fn edge_null_coalesces_to_zero() {
    // U4/U5: the QUIRK — `null` passes leg 1 (typeof "object") and
    // coalesces via `?? 0` into 0: with source 0 the comparison is
    // 0 === 0 => TRUE; with source 7 => FALSE.
    assert!(run_should_use_route_container(
        UserContextIdState::Null,
        false,
        workspaces(Some(true), Some(0))
    ));
    assert!(!run_should_use_route_container(
        UserContextIdState::Null,
        false,
        workspaces(Some(true), Some(7))
    ));
}

#[test]
fn behavioral_external_always_routes() {
    // U6: the external leg WINS — fromExternal true answers true
    // for ANY userContextId state (undefined, Number mismatch,
    // Null) and ANY workspaces state.
    assert!(run_should_use_route_container(
        UserContextIdState::Undefined,
        true,
        workspaces(None, None)
    ));
    assert!(run_should_use_route_container(
        UserContextIdState::Number(3),
        true,
        workspaces(Some(true), Some(7))
    ));
    assert!(run_should_use_route_container(
        UserContextIdState::Null,
        true,
        workspaces(None, None)
    ));
}

#[test]
fn unit_nullish_workspaces_false() {
    // U7: workspaces nullish (None) — leg 2 answers false EVEN
    // with a matching container id (the enabled leg comes FIRST).
    assert!(!run_should_use_route_container(
        UserContextIdState::Number(7),
        false,
        workspaces(None, None)
    ));
}

#[test]
fn unit_disabled_workspaces_beat_match() {
    // U8: the leg-2 precedence — disabled workspaces (Some(false))
    // answer false EVEN when the container comparison WOULD match
    // (Number(7) vs source 7).
    assert!(!run_should_use_route_container(
        UserContextIdState::Number(7),
        false,
        workspaces(Some(false), Some(7))
    ));
}

#[test]
fn edge_zero_container_matches_null() {
    // U4 blend: source None coalesces via `?? 0` into 0 — the Null
    // tab state and Number(0) BOTH match it; Number(3) does NOT.
    assert!(run_should_use_route_container(
        UserContextIdState::Null,
        false,
        workspaces(Some(true), None)
    ));
    assert!(run_should_use_route_container(
        UserContextIdState::Number(0),
        false,
        workspaces(Some(true), None)
    ));
    assert!(!run_should_use_route_container(
        UserContextIdState::Number(3),
        false,
        workspaces(Some(true), None)
    ));
}

#[test]
fn behavioral_zero_is_a_real_container_id() {
    // U7 control: source Some(0) with Number(0) — 0 === 0 TRUE;
    // the zero id is NOT treated as absent (probe U7 second leg).
    assert!(run_should_use_route_container(
        UserContextIdState::Number(0),
        false,
        workspaces(Some(true), Some(0))
    ));
    assert!(!run_should_use_route_container(
        UserContextIdState::Number(1),
        false,
        workspaces(Some(true), Some(0))
    ));
}

#[test]
fn purity_deterministic_x1000() {
    // U9: the predicate is DETERMINISTIC per (state, external,
    // enabled, source) — 1000 runs with the witness
    // re-derivation (the independent path).
    for i in 0..1000_i64 {
        let state = match i % 3 {
            0 => UserContextIdState::Undefined,
            1 => UserContextIdState::Null,
            _ => UserContextIdState::Number(i % 4),
        };
        let external = i % 5 == 0;
        let enabled = i % 2 == 0;
        let source = i % 4;
        let probe = WorkspacesProbe {
            workspaces_enabled: if enabled { Some(true) } else { Some(false) },
            source_container_id: Some(source),
        };
        let got = run_should_use_route_container(state, external, probe);
        let expect = if matches!(state, UserContextIdState::Undefined) || external {
            true
        } else if !enabled {
            false
        } else {
            let tab = match state {
                UserContextIdState::Number(id) => id,
                _ => 0,
            };
            tab == source
        };
        assert_eq!(got, expect, "iteration {i}");
    }
}
