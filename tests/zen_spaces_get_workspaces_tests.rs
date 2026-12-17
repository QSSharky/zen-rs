// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getWorkspaces(lieToMe = false)` —
// `src/zen/spaces/ZenSpaceManager.mjs:824` (Q2681 — size 9): the
// TWO-LEG body (lie leg: ambient importESModule + getClonedSpaces
// chain; cache leg: spread copy of the `_workspaceCache` array).
// Citation: ZenSpaceManager.mjs:824 — the queue row Q2681 (own
// line, exact, no range). Pins from probe b194_probe.js P1 (Node
// v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::{get_workspaces, Workspace};
use std::cell::Cell;

fn ws(uuid: &str, cid: usize) -> Workspace {
    Workspace {
        uuid: uuid.to_string(),
        container_tab_id: cid,
    }
}

/// The IN-TEST reference — an independent two-leg model.
fn ref_get(lie: bool, cloned: Vec<Workspace>, cache: &[Workspace]) -> Vec<Workspace> {
    if lie {
        cloned
    } else {
        cache.to_vec()
    }
}

#[test]
fn unit_lie_leg_seam_answer_passthrough() {
    // P1: the lie leg — the seam's answer passes through (the
    // importESModule + getClonedSpaces chain is host-side).
    let cache = vec![ws("a", 1), ws("b", 2)];
    let out = get_workspaces(true, || vec![ws("cloned", 0)], &cache);
    assert_eq!(out, vec![ws("cloned", 0)]);
}

#[test]
fn unit_lie_leg_cache_never_read() {
    // P1: the lie leg — the cache is IRRELEVANT (the seam answers;
    // the cache contents cannot leak into the answer).
    let cache = vec![ws("poison", 9)];
    let out = get_workspaces(true, || vec![], &cache);
    assert!(out.is_empty());
    let out2 = get_workspaces(true, || vec![ws("lie", 7)], &cache);
    assert_eq!(out2, vec![ws("lie", 7)]);
}

#[test]
fn unit_cache_leg_copy_contents() {
    // P1: the cache leg — the spread COPY: a NEW vector with the
    // same contents (the `_workspaceCache` array is `:65`-initialised).
    let cache = vec![ws("a", 1), ws("b", 2)];
    let out = get_workspaces(false, || vec![ws("never", 0)], &cache);
    assert_eq!(out, cache);
}

#[test]
fn unit_cache_leg_mutation_isolated() {
    // P1: mutating the RETURNED vector does not touch the source
    // (the spread copies — value isolation).
    let cache = vec![ws("a", 1)];
    let mut out = get_workspaces(false, || vec![], &cache);
    out.push(ws("extra", 2));
    assert_eq!(cache.len(), 1);
    assert_eq!(out.len(), 2);
}

#[test]
fn unit_seam_called_at_most_once() {
    // P1: the lie seam fires EXACTLY ONCE per invocation — and
    // NEVER on the cache leg.
    let calls = Cell::new(0);
    let _ = get_workspaces(
        true,
        || {
            calls.set(calls.get() + 1);
            vec![]
        },
        &[],
    );
    assert_eq!(calls.get(), 1);
    let _ = get_workspaces(
        false,
        || {
            calls.set(calls.get() + 1);
            vec![]
        },
        &[],
    );
    assert_eq!(calls.get(), 1); // unchanged — the cache leg skips it
}

#[test]
fn unit_reference_equivalence() {
    // The port's answer equals the IN-TEST reference's for every
    // leg combo.
    let cache = vec![ws("a", 1), ws("b", 2)];
    let cloned = vec![ws("cloned", 0)];
    for lie in [true, false] {
        let mut seam_calls = 0;
        let port = get_workspaces(
            lie,
            || {
                seam_calls += 1;
                cloned.clone()
            },
            &cache,
        );
        assert_eq!(port, ref_get(lie, cloned.clone(), &cache));
        assert_eq!(seam_calls, usize::from(lie));
    }
}

#[test]
fn unit_family_q2679_q2682_load_seams() {
    // Family pins: the DONE consumers load through this shape —
    // Q2679 `get_workspace_from_id` (the find leg) and Q2682
    // `get_workspaces_for_session_store` (the serialization leg)
    // receive the SAME workspace list the port produces.
    let cache = vec![ws("target", 3), ws("other", 4)];
    let workspaces = get_workspaces(false, || vec![], &cache);
    let found =
        rewritten_rust::zen::spaces::get_workspace_from_id("target", || Ok(workspaces.clone()));
    assert_eq!(found.map(|w| w.uuid), Some("target".to_string()));
    let serialized = rewritten_rust::zen::spaces::get_workspaces_for_session_store(
        || workspaces.clone(),
        |_| None,
    );
    assert_eq!(serialized.len(), 2);
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 rounds — the leg answers are exact every round
    // (the port holds no state).
    let cache = vec![ws("a", 1)];
    for i in 0..1000 {
        let lie = i % 2 == 0;
        let out = get_workspaces(lie, || vec![ws("lie", 0)], &cache);
        assert_eq!(out, ref_get(lie, vec![ws("lie", 0)], &cache));
    }
}

#[test]
fn security_no_data_surface() {
    // SECURITY: the port touches ONLY the injected seam and the
    // cache slice — no ambient ChromeUtils/importESModule access
    // at this position (the chain is host-side; the VERBATIM
    // resource path is documented in the port doc). No DOM. The
    // cache-leg witness: the seam is NEVER invoked there.
    let invoked = Cell::new(false);
    let out = get_workspaces(
        false,
        || {
            invoked.set(true);
            vec![]
        },
        &[ws("x", 0)],
    );
    assert_eq!(out.len(), 1);
    assert!(!invoked.get());
}
