// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::{opens_when_done, DownloadOpenState};

/// Build the carrier with the two observed members.
fn state(stopped: bool, launch_when_succeeded: bool) -> DownloadOpenState {
    DownloadOpenState {
        stopped,
        launch_when_succeeded,
    }
}

/// Independent reference model: the `:337` conjunction as explicit
/// control flow. Distinct code path from the unit.
fn reference(stopped: bool, launch_when_succeeded: bool) -> bool {
    if stopped {
        false
    } else if launch_when_succeeded {
        true
    } else {
        false
    }
}

#[test]
fn unit_true_only_when_not_stopped_and_launch_set() {
    // Observed contract (`ZenLibraryWidget.sys.mjs:336-338`):
    // `!stopped && !!launchWhenSucceeded` — the single true cell.
    assert!(opens_when_done(state(false, true)));
}

#[test]
fn unit_false_when_stopped_even_with_launch_set() {
    // The `!stopped` guard folds the carrier to `false` — the first `&&`
    // operand (`:337` operand order preserved).
    assert!(!opens_when_done(state(true, true)));
}

#[test]
fn unit_false_when_running_but_launch_unset() {
    assert!(!opens_when_done(state(false, false)));
}

#[test]
fn unit_false_when_stopped_and_launch_unset() {
    assert!(!opens_when_done(state(true, false)));
}

#[test]
fn edge_domain_is_exhaustive() {
    // The boolean domain `{true, false}`² — all four cells; the `!!`
    // fold is exact over the write side's round-trip domain (`:347`).
    for stopped in [false, true] {
        for launch in [false, true] {
            let expected = !stopped && launch;
            assert_eq!(
                opens_when_done(state(stopped, launch)),
                expected,
                "stopped={stopped} launch={launch}"
            );
        }
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Grid over the domain: the answer equals the reference encoding in
    // every cell.
    for stopped in [false, true] {
        for launch in [false, true] {
            assert_eq!(
                opens_when_done(state(stopped, launch)),
                reference(stopped, launch),
                "stopped={stopped} launch={launch}"
            );
        }
    }
}

#[test]
fn member_selection_pin() {
    // Distinct carriers differing in each single member: each answer
    // follows its own carrier (never cross-wired, never a fixed value) —
    // the unit reads `stopped` and `launchWhenSucceeded` and nothing
    // else.
    assert!(opens_when_done(state(false, true)));
    assert!(!opens_when_done(state(true, true)));
    assert!(!opens_when_done(state(false, false)));
    assert!(!opens_when_done(state(true, false)));
}

#[test]
fn purity_repeated_calls_are_stable() {
    // No hidden state: repeated calls over the same carrier agree; the
    // carrier survives the call untouched (it is `Copy`).
    let first = state(false, true);
    for _ in 0..3 {
        assert!(opens_when_done(first));
    }
    assert!(!first.stopped);
    assert!(first.launch_when_succeeded);
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the carrier is two `bool`s: payloads are not
    // representable — pinned by the type. The other observed members of
    // the download object (`_launchedFromPanel` `:348`, `succeeded`
    // `:365` side — recorded) are host state outside this position.
    // Nothing is interpreted, no DOM, no command execution, no panic.
    for payload in ["<script>alert(1)</script>", "javascript:", "; rm -rf /"] {
        let _ = payload; // labeled; the type domain pins the surface away.
        assert!(opens_when_done(state(false, true)), "payload={payload:?}");
        assert!(!opens_when_done(state(true, true)), "payload={payload:?}");
    }
}
