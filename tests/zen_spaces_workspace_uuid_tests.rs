// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get workspaceUuid()` —
// `src/zen/spaces/ZenSpace.mjs:382` (Q2539): the uuid read as a
// RAW passthrough of `this.id` (the B124 overflows field-read
// precedent; the seam is named after the field it reads — B122
// convention). Pins from probe b128_probe.js P2/P6/P7/P8 (Node
// v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::workspace_uuid;

#[test]
fn unit_identity_passthrough() {
    // P2a: the raw id flows through unchanged.
    let got = workspace_uuid(|| "uuid-42".to_string());
    assert_eq!(got, "uuid-42");
}

#[test]
fn unit_empty_id_no_guard() {
    // P2b: NO guard — the empty id passes through.
    let got = workspace_uuid(|| String::new());
    assert_eq!(got, "");
}

#[test]
fn unit_cyrillic_and_space_domain() {
    // The id is opaque host data — any UTF-8 travels raw.
    let got = workspace_uuid(|| "воркспэйс 42".to_string());
    assert_eq!(got, "воркспэйс 42");
    let got2 = workspace_uuid(|| "a b\tc".to_string());
    assert_eq!(got2, "a b\tc");
}

#[test]
fn unit_seam_called_exactly_once() {
    // EXACTLY one read per call — no caching, no second read.
    let reads = std::cell::Cell::new(0_usize);
    let read = || {
        reads.set(reads.get() + 1);
        "x".to_string()
    };
    let got = workspace_uuid(read);
    assert_eq!(got, "x");
    assert_eq!(reads.get(), 1);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference (ZenSpace.mjs:383): identity.
    let reference = |id: &str| id.to_string();
    for id in ["", "uuid-42", "a", "0", "з"] {
        let expected = reference(id);
        let got = workspace_uuid(|| id.to_string());
        assert_eq!(got, expected, "id={id}");
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P7: 1000 calls — the identical passthrough.
    for i in 0..1000 {
        let id = format!("uuid-{i}");
        let got = workspace_uuid(move || id.clone());
        assert_eq!(got, format!("uuid-{i}"), "i={i}");
    }
}

#[test]
fn security_id_travels_as_data() {
    // P8b: the id is data — markup-shaped content is NOT
    // interpreted (no surface inside the port).
    let hostile = "<script>alert(1)</script>";
    let got = workspace_uuid(|| hostile.to_string());
    assert_eq!(got, hostile);
    assert_eq!(got.len(), hostile.len());
}

#[test]
fn family_link_b127_consumer() {
    // P6e: the uuid feeds on_gradient_cache_changed — the B127
    // port's uuid parameter takes exactly this &str. Here the
    // linkage is pinned by shape: the port returns the raw id,
    // which the consumer chain uses verbatim.
    let id = "ws-7";
    let uuid = workspace_uuid(|| id.to_string());
    assert_eq!(uuid, "ws-7");
    // The B127 consumer signature check is compile-time: it takes
    // &str — the passthrough output feeds it without transform.
    let fed: &str = &uuid;
    assert_eq!(fed, "ws-7");
}
