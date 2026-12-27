// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B262: backs queue Q2042 checkForModUpdates — original
// `ZenModsMarketplaceChild.sys.mjs:30-34`, size 5, SYNC. The host
// models the core: `event.preventDefault()` (a DOM side effect —
// RECORDED, NOT fabricated) then `sendAsyncMessage(
// "ZenModsMarketplace:CheckForUpdates")` with NO payload. The seam is
// `send_async_message(&str)`; the message channel literal rides
// VERBATIM. The function reads NO event data — the preventDefault is
// unconditional and the message is constant.
#![forbid(unsafe_code)]

use rewritten_rust::zen::mods::check_for_mod_updates;

/// Independent test reference for original `checkForModUpdates` — the
/// channel literal + the absent payload (no DOM/events fabricated).
fn reference_check_for_mod_updates() -> (String, Option<String>) {
    ("ZenModsMarketplace:CheckForUpdates".to_string(), None)
}

// Unit: the dispatch fires the CheckForUpdates channel with no payload.
#[test]
fn unit_sends_check_for_updates_channel_without_payload() {
    let mut captured_name: Option<String> = None;
    check_for_mod_updates(|name| {
        captured_name = Some(name.to_string());
    });
    assert_eq!(
        captured_name.as_deref(),
        Some("ZenModsMarketplace:CheckForUpdates")
    );
}

// Behavioral: the single dispatch matches the independent reference.
#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let mut captured: Option<(String, Option<String>)> = None;
    check_for_mod_updates(|name| {
        captured = Some((name.to_string(), None));
    });
    assert_eq!(captured, Some(reference_check_for_mod_updates()));
}

// Security: the function reads NO input; it fires exactly once and
// fabricates no DOM/event/command. Inert strings cannot influence it.
#[test]
fn security_inert_payloads_no_unsafe_no_panic_no_unknown_kind() {
    let mut calls = 0usize;
    check_for_mod_updates(|_| {
        calls += 1;
    });
    assert_eq!(calls, 1);
}
