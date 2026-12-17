// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#opensWhenDone()` —
// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:409`
// (Q1562 — size 3): the open-when-done predicate —
// `!stopped && !!launchWhenSucceeded` (the `!!` projection on the
// observed bool member is the identity — the B014 precedent).
// Citation: ZenLibraryDownloadsSection.mjs:409 — the queue row
// Q1562 (own line, exact, no range). Sibling (name-only — the B169
// audit lesson): the widget-side byte-identical twin (Q1417 —
// twin-contrast pin below). Pins from probe b191_probe.js P2/AS/
// Purity (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::library::sections::downloads::{opens_when_done, DownloadsOpenState};

/// The IN-TEST reference — an independent truth-table model.
fn ref_owed(stopped: bool, launch: bool) -> bool {
    !stopped && launch
}

#[test]
fn unit_truth_table() {
    // P2: the full truth table — t/t→true, t/f→false, f/t→false,
    // f/f→false (the conjunction of the negated `stopped` and the
    // projected `launchWhenSucceeded`).
    for stopped in [true, false] {
        for launch in [true, false] {
            let out = opens_when_done(DownloadsOpenState {
                stopped,
                launch_when_succeeded: launch,
            });
            assert_eq!(out, ref_owed(stopped, launch), "{stopped}/{launch}");
        }
    }
    assert!(opens_when_done(DownloadsOpenState {
        stopped: false,
        launch_when_succeeded: true
    }));
    assert!(!opens_when_done(DownloadsOpenState {
        stopped: false,
        launch_when_succeeded: false
    }));
    assert!(!opens_when_done(DownloadsOpenState {
        stopped: true,
        launch_when_succeeded: true
    }));
    assert!(!opens_when_done(DownloadsOpenState {
        stopped: true,
        launch_when_succeeded: false
    }));
}

#[test]
fn unit_stopped_dominates() {
    // The negated `stopped` DOMINATES: stopped=true → false
    // REGARDLESS of `launchWhenSucceeded` (the short-circuit
    // operand order is preserved — neither operand carries an
    // observed side effect).
    assert!(!opens_when_done(DownloadsOpenState {
        stopped: true,
        launch_when_succeeded: true
    }));
    assert!(!opens_when_done(DownloadsOpenState {
        stopped: true,
        launch_when_succeeded: false
    }));
}

#[test]
fn unit_projection_identity() {
    // The `!!` projection on the observed bool member is the
    // IDENTITY (the B014 precedent) — launch=false → false;
    // launch=true → true (given stopped=false).
    assert!(!opens_when_done(DownloadsOpenState {
        stopped: false,
        launch_when_succeeded: false
    }));
    assert!(opens_when_done(DownloadsOpenState {
        stopped: false,
        launch_when_succeeded: true
    }));
}

#[test]
fn unit_input_untouched() {
    // D1: the predicate reads the carrier only — the value passes
    // through unchanged (Copy — the port cannot mutate anything
    // observable).
    let state = DownloadsOpenState {
        stopped: false,
        launch_when_succeeded: true,
    };
    let out = opens_when_done(state);
    assert!(out);
    assert!(
        !state.stopped && state.launch_when_succeeded,
        "input unchanged"
    );
}

#[test]
fn unit_reference_equivalence() {
    // The port's answer equals the IN-TEST reference's for every
    // combo.
    for stopped in [true, false] {
        for launch in [true, false] {
            let out = opens_when_done(DownloadsOpenState {
                stopped,
                launch_when_succeeded: launch,
            });
            assert_eq!(out, ref_owed(stopped, launch));
        }
    }
}

#[test]
fn unit_family_twin_widget_identical() {
    // AS twin (probe): the widget-side byte-identical twin (Q1417 —
    // full-path sibling, the B174/B175 precedent) answers IDENTICALLY
    // on the same member values (the twin distinctness is in the
    // POSITION, not the body).
    for stopped in [true, false] {
        for launch in [true, false] {
            let downloads = opens_when_done(DownloadsOpenState {
                stopped,
                launch_when_succeeded: launch,
            });
            let widget = rewritten_rust::zen::library::widget::opens_when_done(
                rewritten_rust::zen::library::widget::DownloadOpenState {
                    stopped,
                    launch_when_succeeded: launch,
                },
            );
            assert_eq!(downloads, widget, "{stopped}/{launch}");
        }
    }
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 rounds — the answer is exact every round (the
    // port holds no state).
    for i in 0..1000 {
        let stopped = i % 3 == 0;
        let launch = i % 2 == 0;
        let expected = ref_owed(stopped, launch);
        assert_eq!(
            opens_when_done(DownloadsOpenState {
                stopped,
                launch_when_succeeded: launch
            }),
            expected
        );
    }
}

#[test]
fn security_no_data_surface() {
    // SECURITY: the port takes the carrier ONLY — the seam-free
    // shape is the pin (no closure, no host state, no FFI). The
    // carrier exposes exactly the two observed members. No DOM, no
    // panic.
    let out = opens_when_done(DownloadsOpenState {
        stopped: false,
        launch_when_succeeded: true,
    });
    assert!(out);
}
