// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::common::clear_emojis;
use rewritten_rust::zen::common::EmojiPickerState;

fn reference_clear(state: EmojiPickerState) -> EmojiPickerState {
    // Independent test reference: explicit construction of the post-`delete`
    // state — the field is absent (`None`), regardless of the prior value.
    EmojiPickerState { emojis: None }
}

#[test]
fn unit_present_field_becomes_absent() {
    // The original `delete this._emojis;` removes the private field; after
    // the call the field reads as absent (`undefined`) — modeled as None.
    let state = EmojiPickerState { emojis: Some(42) };
    let cleared = clear_emojis(state);
    assert_eq!(cleared.emojis, None);
    assert_eq!(cleared, EmojiPickerState { emojis: None });
}

#[test]
fn unit_absent_field_stays_absent() {
    // Idempotence: `delete` on an already absent property keeps it absent;
    // clearing twice is the same as clearing once.
    let state = EmojiPickerState { emojis: None };
    let once = clear_emojis(state);
    let twice = clear_emojis(once);
    assert_eq!(once.emojis, None);
    assert_eq!(twice, once);
}

#[test]
fn edge_handle_extremes() {
    // The cache handle is opaque — its value never enters the transition;
    // extremes (0 / u64::MAX) clear to absent like any other value.
    for handle in [0u64, 1, u64::MAX] {
        let state = EmojiPickerState {
            emojis: Some(handle),
        };
        assert_eq!(clear_emojis(state).emojis, None);
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let cases: [Option<u64>; 6] = [
        None,
        Some(0),
        Some(1),
        Some(u64::MAX),
        Some(123456789),
        Some(987654321),
    ];
    for emojis in cases {
        let state = EmojiPickerState { emojis };
        assert_eq!(
            clear_emojis(state),
            reference_clear(state),
            "mismatch for Some/None field {emojis:?}"
        );
    }
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Option<u64>-handle domain: `<script>`, `javascript:`, `; rm -rf /`,
    // `<script>alert(1)</script>` are not representable as inputs
    // (type-level guarantee); no DOM/FFI/command execution; the transition
    // is a pure field assignment — no panic path.
    let hostile = EmojiPickerState {
        emojis: Some(u64::MAX),
    };
    assert_eq!(clear_emojis(hostile), reference_clear(hostile));
    // Determinism: the same carrier clears to the same state every time.
    let state = EmojiPickerState { emojis: Some(5) };
    assert_eq!(clear_emojis(state), clear_emojis(state));
}
