// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `workspaceBeingEdited` getter —
// `src/zen/spaces/ZenGradientGenerator.mjs:2408` (Q2505):
// `getWorkspaceFromId(id) ?? getActiveWorkspace()` — the `??` chain with
// LAZY fallback. Probe pins (/tmp/opencode/b092_probe.js W1–W4): from_id
// hit → fallback NEVER called (counter 0); from_id miss / null id →
// fallback fires exactly once; both miss → None. Seam: the ambient
// gZenWorkspaces resolvers. NOT original-code runs.
use rewritten_rust::zen::spaces::{workspace_being_edited, Workspace};
use std::cell::Cell;
use std::cell::RefCell;

fn ws(uuid: &str, tab: usize) -> Workspace {
    Workspace {
        uuid: uuid.to_string(),
        container_tab_id: tab,
    }
}

#[test]
fn unit_from_id_hit_lazy_fallback() {
    // Probe W1: the id lookup wins; the fallback is NOT called (?? laziness).
    let active_calls = Cell::new(0usize);
    let got = workspace_being_edited(
        &Some("uuid-1".to_string()),
        &|id| {
            assert_eq!(id, Some("uuid-1"));
            Some(ws("w1", 3))
        },
        &|| {
            active_calls.set(active_calls.get() + 1);
            Some(ws("active", 0))
        },
    );
    assert_eq!(got.map(|w| w.uuid), Some("w1".to_string()));
    assert_eq!(active_calls.get(), 0);
}

#[test]
fn unit_fallback_on_miss() {
    // Probe W2: the id lookup misses → the fallback fires exactly once.
    let active_calls = Cell::new(0usize);
    let got = workspace_being_edited(&Some("uuid-9".to_string()), &|_| None, &|| {
        active_calls.set(active_calls.get() + 1);
        Some(ws("active-w", 0))
    });
    assert_eq!(got.map(|w| w.uuid), Some("active-w".to_string()));
    assert_eq!(active_calls.get(), 1);
}

#[test]
fn branch_both_miss_none() {
    // Probe W3: both resolvers miss → None (no panic, no default).
    let got = workspace_being_edited(&Some("uuid-9".to_string()), &|_| None, &|| None);
    assert_eq!(got, None);
}

#[test]
fn branch_null_id_falls_back() {
    // Probe W4: the null editing state reaches getWorkspaceFromId as
    // None (the ambient null-lookup semantics are the caller's) →
    // fallback.
    let seen = RefCell::new(None::<Option<String>>);
    let got = workspace_being_edited(
        &None,
        &|id| {
            *seen.borrow_mut() = Some(id.map(|s| s.to_string()));
            None
        },
        &|| Some(ws("a", 1)),
    );
    assert_eq!(*seen.borrow(), Some(None));
    assert_eq!(got.map(|w| w.uuid), Some("a".to_string()));
}

#[test]
fn branch_fallback_laziness_counter() {
    // Family: on a from_id HIT the fallback counter stays 0 across
    // repeated calls; on misses it grows 1 per call. (Inline closures —
    // named closures do NOT get the HRTB generality for
    // `&dyn Fn(Option<&str>)`.)
    let active_calls = Cell::new(0usize);
    for _ in 0..3 {
        let _ =
            workspace_being_edited(&Some("uuid-1".to_string()), &|_| Some(ws("w1", 3)), &|| {
                active_calls.set(active_calls.get() + 1);
                Some(ws("active", 0))
            });
    }
    assert_eq!(active_calls.get(), 0);
    for _ in 0..2 {
        let _ = workspace_being_edited(&None, &|_| None, &|| {
            active_calls.set(active_calls.get() + 1);
            Some(ws("active", 0))
        });
    }
    assert_eq!(active_calls.get(), 2);
}

#[test]
fn domain_workspace_identity() {
    // Domain: the Workspace value (uuid, container_tab_id) round-trips
    // through both seams unchanged (owned-value convention).
    let got = workspace_being_edited(
        &Some("uuid-7".to_string()),
        &|_| Some(ws("w-9", 42)),
        &|| Some(ws("active", 0)),
    );
    assert_eq!(
        got,
        Some(Workspace {
            uuid: "w-9".to_string(),
            container_tab_id: 42
        })
    );
}

#[test]
fn purity_determinism() {
    // Repeated identical seam sets → identical results.
    for _ in 0..3 {
        let got = workspace_being_edited(&Some("uuid-1".to_string()), &|_| None, &|| {
            Some(ws("active", 5))
        });
        assert_eq!(
            got.map(|w| (w.uuid, w.container_tab_id)),
            Some(("active".to_string(), 5))
        );
    }
}
