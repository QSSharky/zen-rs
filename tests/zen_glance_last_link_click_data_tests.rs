// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `set lastLinkClickData(data)` —
// `src/zen/glance/ZenGlanceManager.mjs:502` (Q1228 — size 3).
// Citation: ZenGlanceManager.mjs:502 — the queue row Q1228 (own
// line, exact, no range — THIS binary cites its own line ONLY; the
// getter-direction binary cites its own line only — the citation
// separation keeps the R4 edges disjoint, the B175 attribution
// plan). Sibling (name-only — the B169 audit lesson): the getter
// direction (Q1229). Pins from probe b175_probe.js S1–S5, P-L
// (Node v24 host-language reimplementation; NOT original-code
// runs). Import shape (B175 plan): the SETTER is reached via its
// FULL module path (the canonical-name module split — the B173
// precedent; aliased here so the call sites read as before), the
// getter via the parent re-export — the import segments give the
// setter module the unique affinity win for this row's line.
use rewritten_rust::zen::glance::manager_link_click_set::last_link_click_data as set_last_link_click_data;
use rewritten_rust::zen::glance::{
    last_link_click_data, LastLinkClickDataStore, LinkClickDataInitial, LinkClickDataPayload,
};

fn injected(tag: u64) -> LinkClickDataPayload {
    LinkClickDataPayload::Injected(tag)
}

fn initial() -> LinkClickDataPayload {
    LinkClickDataPayload::Initial(LinkClickDataInitial {
        client_x: 0.0,
        client_y: 0.0,
        height: 0.0,
        width: 0.0,
    })
}

/// Independent reference for the getter: an explicit per-variant
/// reconstruction — a distinct mechanism from the direct field copy.
fn reference_get(value: &LinkClickDataPayload) -> LinkClickDataPayload {
    match *value {
        LinkClickDataPayload::Initial(shape) => {
            LinkClickDataPayload::Initial(LinkClickDataInitial {
                client_x: shape.client_x,
                client_y: shape.client_y,
                height: shape.height,
                width: shape.width,
            })
        }
        LinkClickDataPayload::Injected(identity) => LinkClickDataPayload::Injected(identity),
    }
}

/// Independent reference for the setter: a one-slot sequence — the answer
/// after the writes is the last element (a sequence model, not a field
/// store).
fn reference_last_write(writes: &[LinkClickDataPayload]) -> Option<LinkClickDataPayload> {
    writes.last().copied()
}

#[test]
fn unit_initial_store_reads_observed_initial() {
    // Field init `:34` — `{ clientX: 0, clientY: 0, height: 0, width: 0 }`.
    let store = LastLinkClickDataStore::new();
    assert_eq!(last_link_click_data(&store), initial());
}

#[test]
fn unit_setter_roundtrip() {
    // `:503` — a pure store; the getter `:512` returns it unchanged.
    let mut store = LastLinkClickDataStore::new();
    set_last_link_click_data(&mut store, injected(7));
    assert_eq!(last_link_click_data(&store), injected(7));
}

#[test]
fn edge_last_write_wins() {
    // Overwrite semantics: the second write replaces the first (`:503`).
    let mut store = LastLinkClickDataStore::new();
    set_last_link_click_data(&mut store, injected(1));
    set_last_link_click_data(&mut store, injected(2));
    assert_eq!(last_link_click_data(&store), injected(2));
}

#[test]
fn edge_stores_are_independent() {
    // The field is per-manager host state: writes to one store never touch
    // another, and an initial store keeps its init object.
    let mut first = LastLinkClickDataStore::new();
    let mut second = LastLinkClickDataStore::new();
    set_last_link_click_data(&mut first, injected(3));
    assert_eq!(last_link_click_data(&second), initial());
    set_last_link_click_data(&mut second, initial());
    assert_eq!(last_link_click_data(&first), injected(3));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let payloads = [injected(0), initial(), injected(u64::MAX)];
    let mut store = LastLinkClickDataStore::new();
    let mut writes: Vec<LinkClickDataPayload> = Vec::new();
    // Before any write: the getter answer equals the independent reference
    // of the field state (the observed init object).
    assert_eq!(last_link_click_data(&store), reference_get(&store.value));
    for payload in payloads {
        set_last_link_click_data(&mut store, payload);
        writes.push(payload);
        assert_eq!(last_link_click_data(&store), reference_get(&store.value));
    }
    // The sequence model agrees with the pair after the writes.
    assert_eq!(
        reference_last_write(&writes),
        Some(last_link_click_data(&store))
    );
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the payload variants carry f64/u64 members only (the
    // observed initial shape and the injected identity tag), so inert
    // strings are not representable, pinned by the type; the unit stores
    // and loads the handle without interpretation. No DOM, no FFI, no
    // command execution, no panic. The spread consumer (`:576-581`) and
    // the observed writers (`ZenContentHandlerParent.sys.mjs:51`,
    // `ZenShareManager.mjs:677`) are separate positions.
    let mut store = LastLinkClickDataStore::new();
    set_last_link_click_data(&mut store, injected(u64::MAX));
    assert_eq!(last_link_click_data(&store), injected(u64::MAX));
    set_last_link_click_data(&mut store, initial());
    assert_eq!(last_link_click_data(&store), initial());
}
