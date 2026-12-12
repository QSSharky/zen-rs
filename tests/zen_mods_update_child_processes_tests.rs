// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::mods::{update_child_processes, ModChangedPayload};

/// Run the unit with a recording `sendAsyncMessage` seam; returns the
/// received pair (channel, mod id) and the call count.
fn run(mod_id: &str) -> ((String, String), u64) {
    let mut seen: Option<(String, String)> = None;
    let mut fired: u64 = 0;
    update_child_processes(mod_id, |channel, payload| {
        seen = Some((channel.to_string(), payload.mod_id.to_string()));
        fired += 1;
    });
    (seen.unwrap_or_default(), fired)
}

#[test]
fn unit_sends_mod_changed_channel_with_mod_id() {
    // Observed contract (`ZenModsMarketplaceParent.sys.mjs:65-67`): the
    // injected `sendAsyncMessage` seam receives the fixed channel
    // "ZenModsMarketplace:ModChanged" first and the payload carrying
    // `modId` second, exactly once.
    let ((channel, mod_id), fired) = run("zen-mod-42");
    assert_eq!(channel, "ZenModsMarketplace:ModChanged");
    assert_eq!(mod_id, "zen-mod-42");
    assert_eq!(fired, 1);
}

#[test]
fn channel_pinned_exactly() {
    // The pinned channel, witnessed two ways: direct comparison and
    // char-count/prefix/suffix witnesses (distinct from string
    // equality). 29 chars; the ":ModChanged" tail distinguishes it from
    // the other observed channel in the original file (family pin).
    assert_eq!("ZenModsMarketplace:ModChanged".chars().count(), 29);
    assert!("ZenModsMarketplace:ModChanged".starts_with("ZenModsMarketplace:"));
    assert!("ZenModsMarketplace:ModChanged".ends_with(":ModChanged"));
    let ((channel, _), _) = run("any");
    assert_eq!(channel, "ZenModsMarketplace:ModChanged");
}

#[test]
fn edge_empty_mod_id_passes_through() {
    // The unit interprets nothing: an empty mod id goes to the seam as
    // the empty string; whatever the host does with it is host-side
    // (recorded).
    let ((channel, mod_id), fired) = run("");
    assert_eq!(channel, "ZenModsMarketplace:ModChanged");
    assert_eq!(mod_id, "");
    assert_eq!(fired, 1);
}

#[test]
fn payload_mod_id_not_cached_or_swapped() {
    // Distinct mod-id values: the seam must see each one in the payload
    // unchanged — no caching, no swap, no normalization.
    let ((left_channel, left_id), _) = run("/left-mod");
    let ((right_channel, right_id), _) = run("/right-mod");
    assert_eq!(left_channel, "ZenModsMarketplace:ModChanged");
    assert_eq!(right_channel, "ZenModsMarketplace:ModChanged");
    assert_eq!(left_id, "/left-mod");
    assert_eq!(right_id, "/right-mod");
}

#[test]
fn behavioral_payload_is_the_observed_shape() {
    // Independent witness (distinct code path): the seam receives the
    // payload struct itself — one observed field, `mod_id`, equal to
    // the constructed payload; the channel is the pinned constant.
    update_child_processes("zen-mod-7", |channel, payload: ModChangedPayload| {
        assert_eq!(channel, "ZenModsMarketplace:ModChanged");
        assert_eq!(payload.mod_id, "zen-mod-7");
        assert_eq!(
            payload,
            ModChangedPayload {
                mod_id: "zen-mod-7"
            }
        );
    });
}

#[test]
fn family_pin_single_field_payload_and_seam_arity() {
    // Family pin (same carrier): the payload carries exactly one field
    // (witnessed at compile time via the struct literal and via the
    // explicit seam parameter types — no arity drift), and the channel
    // differs from the other observed channel literal in the original
    // file ("ZenModsMarketplace:CheckForUpdatesFinished", `:49` —
    // observed only, not ported).
    let payload = ModChangedPayload { mod_id: "id" };
    assert_eq!(payload.mod_id, "id");
    let seen = std::cell::Cell::new(false);
    update_child_processes("id", |_channel: &str, _payload: ModChangedPayload| {
        seen.set(true);
    });
    assert!(seen.get());
    assert_ne!(
        "ZenModsMarketplace:ModChanged",
        "ZenModsMarketplace:CheckForUpdatesFinished"
    );
    assert_eq!("ZenModsMarketplace:ModChanged".len(), 29);
}

#[test]
fn adversarial_mod_ids_no_panic_passthrough() {
    // Security: adversarial mod-id values pass through to the seam
    // unchanged — NUL byte, traversal segments, slash runs, unicode,
    // very long string — and the unit performs no interpretation, no
    // I/O, no panic.
    let long = "x".repeat(10_000);
    let cases: [&str; 7] = ["a\0b", "..", "/", "//", "", "мод", long.as_str()];
    for case in cases {
        let ((channel, mod_id), fired) = run(case);
        assert_eq!(channel, "ZenModsMarketplace:ModChanged");
        assert_eq!(mod_id, case);
        assert_eq!(fired, 1);
    }
}
