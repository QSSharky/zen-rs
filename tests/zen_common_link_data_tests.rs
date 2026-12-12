// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::common::link_data;
use rewritten_rust::zen::common::ContentHandlerLink;

fn reference_link_data(input: ContentHandlerLink) -> ContentHandlerLink {
    // Independent test reference: explicit field-by-field copy, mirroring the
    // original destructuring/repack contract (output field === input field).
    ContentHandlerLink {
        url: input.url,
        triggering_principal: input.triggering_principal,
    }
}

#[test]
fn unit_pass_through_identity() {
    // The original `return { url, triggeringPrincipal };` repacks the two
    // observed fields untouched: identity per field, no transformation.
    let input = ContentHandlerLink {
        url: 42,
        triggering_principal: 7,
    };
    let output = link_data(input);
    assert_eq!(output.url, input.url);
    assert_eq!(output.triggering_principal, input.triggering_principal);
    assert_eq!(output, input);
}

#[test]
fn unit_distinct_inputs_stay_distinct() {
    // Two different carriers produce two different outputs — no cross-talk,
    // no shared state, no caching between calls.
    let a = ContentHandlerLink {
        url: 1,
        triggering_principal: 2,
    };
    let b = ContentHandlerLink {
        url: 3,
        triggering_principal: 4,
    };
    let out_a = link_data(a);
    let out_b = link_data(b);
    assert_eq!(out_a, a);
    assert_eq!(out_b, b);
    assert_ne!(out_a, out_b);
}

#[test]
fn edge_extreme_handles() {
    // Handle extremes (0 / u64::MAX) on both fields pass through untouched;
    // the unit reads no members, so no arithmetic exists to overflow.
    for url in [0u64, u64::MAX] {
        for principal in [0u64, u64::MAX] {
            let input = ContentHandlerLink {
                url,
                triggering_principal: principal,
            };
            assert_eq!(link_data(input), input);
        }
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let cases: [(u64, u64); 9] = [
        (0, 0),
        (1, 2),
        (42, 7),
        (u64::MAX, 0),
        (0, u64::MAX),
        (u64::MAX, u64::MAX),
        (123456789, 987654321),
        (2, 1),
        (5, 5),
    ];
    for (url, principal) in cases {
        let input = ContentHandlerLink {
            url,
            triggering_principal: principal,
        };
        assert_eq!(
            link_data(input),
            reference_link_data(input),
            "mismatch for ({url}, {principal})"
        );
    }
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // u64-handle-only domain: `<script>`, `javascript:`, `; rm -rf /`,
    // `<script>alert(1)</script>` are not representable as inputs
    // (type-level guarantee); no DOM/FFI/command execution, no string
    // surface; the unit is a pure struct construction — no panic path.
    let hostile = ContentHandlerLink {
        url: u64::MAX,
        triggering_principal: u64::MAX,
    };
    assert_eq!(link_data(hostile), hostile);
    // The input is Copy — the caller's carrier is unchanged by the call.
    let input = ContentHandlerLink {
        url: 9,
        triggering_principal: 8,
    };
    let _ = link_data(input);
    assert_eq!(
        input,
        ContentHandlerLink {
            url: 9,
            triggering_principal: 8,
        }
    );
}
