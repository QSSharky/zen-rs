// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B262: backs queue Q2043 initiateModsMarketplace — original
// `ZenModsMarketplaceChild.sys.mjs:36-41`, size 6, SYNC. The host
// models the core: `this.contentWindow.setTimeout(() => {
// this.addButtons(); this.injectMarketplaceAPI(); }, 0)` — the
// deferred body schedules BOTH calls after a 0 ms timeout. No DOM /
// timer is fabricated; the effects ride the outcome carrier
// (delay + two scheduled flags). The delay literal `0` rides VERBATIM.
#![forbid(unsafe_code)]

use rewritten_rust::zen::mods::{initiate_mods_marketplace, InitiateModsMarketplaceOutcome};

// Unit: the 0 ms timeout schedules BOTH deferred calls.
#[test]
fn unit_schedules_both_calls_after_zero_ms() {
    let outcome = initiate_mods_marketplace();
    assert_eq!(outcome.timeout_delay_ms, 0);
    assert!(outcome.add_buttons_scheduled);
    assert!(outcome.inject_marketplace_api_scheduled);
}

// Behavioral: the outcome matches the expected constant carrier.
#[test]
fn behavioral_equivalence_matches_expected_outcome() {
    assert_eq!(
        initiate_mods_marketplace(),
        InitiateModsMarketplaceOutcome {
            timeout_delay_ms: 0,
            add_buttons_scheduled: true,
            inject_marketplace_api_scheduled: true,
        }
    );
}

// Security: pure constant outcome — no input, no DOM, no timer
// fabricated; deterministic and panic-free.
#[test]
fn security_inert_no_unsafe_no_panic_no_unknown_kind() {
    let a = initiate_mods_marketplace();
    let b = initiate_mods_marketplace();
    assert_eq!(a, b);
    assert_eq!(a.timeout_delay_ms, 0);
}
