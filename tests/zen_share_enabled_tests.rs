// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::share::enabled;

#[test]
fn unit_negates_the_host_read() {
    // Observed contract (`ZenShareManager.mjs:52-54`):
    // `return !gZenWorkspaces.privateWindowOrDisabled;` — the
    // ported unit negates the injected host read: private or
    // disabled workspaces -> not enabled; regular -> enabled.
    assert!(!enabled(true));
    assert!(enabled(false));
}

#[test]
fn contract_pinned_bool_bool_boundary() {
    // Pin: the `bool -> bool` boundary is exact. The host read
    // `privateWindowOrDisabled` (`ZenSpaceManager.mjs:786-788`)
    // is `!this.shouldHaveWorkspaces || !this.currentWindowIsSyncing`
    // — a boolean expression; JS `!` always yields a boolean, so
    // no coercion is observable at the seam (host-read-as-value
    // precedent: B058 `is_toggle`).
    assert!(!enabled(true));
    assert!(enabled(false));
    // The two outcomes are distinct and total:
    assert_ne!(enabled(true), enabled(false));
}

#[test]
fn edge_case_exhaustive_bool_domain_vs_reference() {
    // Exhaustive domain: the full bool domain {false, true}
    // against an independent reference negation written as a
    // distinct code path (if/else, not `!`).
    for value in [false, true] {
        let reference = if value { false } else { true };
        assert_eq!(enabled(value), reference);
    }
    // Idempotence shape: double negation cancels — the unit
    // negates exactly once per call, so enabled(enabled(x)) == x:
    assert_eq!(enabled(enabled(false)), false);
    assert_eq!(enabled(enabled(true)), true);
}

#[test]
fn no_state_deterministic() {
    // Distinct invocations cannot drift: pure negation — no
    // caching, no state. The original getter re-reads the
    // global on every access; the ported unit re-negates the
    // injected value on every call.
    for _ in 0..5 {
        assert!(!enabled(true));
        assert!(enabled(false));
    }
}

#[test]
fn behavioral_consumer_branch_witness() {
    // Independent witness (distinct code path): the observed
    // consumers — `:32` (`init`: hides the share context items
    // when `!this.enabled`), `:41` (delayed-startup guard
    // `!this.enabled && !window.gZenLittleWindow`), `:113`
    // (`#createAndCopyLink` early return), and external
    // `ZenViewSplitter.mjs:1193`
    // (`!gZenShareManager.enabled || !isExistingSplitView`).
    // Model each branch over the ported value.
    let little_window = false;
    // Disabled state (private window): the unit yields false.
    let is_enabled = enabled(true);
    assert!(!is_enabled);
    // `:32` shape — context items hidden:
    let hidden = !is_enabled;
    assert!(hidden);
    // `:41` shape — the startup guard returns early:
    let early_return = !is_enabled && !little_window;
    assert!(early_return);
    // `:113` shape — create-and-copy is blocked:
    let proceeds = is_enabled;
    assert!(!proceeds);
    // ZenViewSplitter:1193 shape — split-view sharing blocked:
    let is_existing_split_view = true;
    let splitter_blocked = !is_enabled || !is_existing_split_view;
    assert!(splitter_blocked);
    // Enabled branch (regular window): everything proceeds.
    let ok = enabled(false);
    assert!(ok);
    assert!(!(!ok && !little_window));
    assert!(ok || !is_existing_split_view);
}

#[test]
fn family_pin_only_getter_and_carrier_coexistence() {
    // Family pin: `enabled` is the only getter of class
    // `nsZenShareManager` (observed: no other `get` member); it
    // is not an override — the base `nsZenDOMOperatedFeature`
    // (`ZenCommonUtils.mjs:81-86`) defines none. The singleton
    // shape (`window.gZenShareManager`, `:891`) is host-side.
    // The carrier's initial-import mocked struct coexists with
    // this port (recorded, not unified — B057 precedent).
    use rewritten_rust::zen::share::ZenShareManager;
    let _manager = ZenShareManager::new();
    assert!(enabled(false));
    assert!(!enabled(true));
}

#[test]
fn adversarial_payloads_total_no_panic() {
    // Security: the unit is total over the bool domain — 10 000
    // alternating invocations against the independent reference
    // negation; no state, no coercion, no panic. The original's
    // missing-global throw (no null-guard) is host-side and
    // cannot reach the ported unit (the value is already read).
    for i in 0..10_000 {
        let value = i % 2 == 0;
        let reference = if value { false } else { true };
        assert_eq!(enabled(value), reference);
    }
    // Boundary extremes stay total:
    assert!(enabled(false));
    assert!(!enabled(true));
}
