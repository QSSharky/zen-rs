// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `syncWorkspaceAccents()` —
// `src/zen/boosts/ZenBoostsManager.sys.mjs:72` (Q0527 — size 10,
// ffi-flag): the for-loop over the «navigator:browser» enumerator +
// the 3-level optional chain (HOST-SIDE read — the empty vec IS the
// chain-break result) + `find(isPrimary) ?? colors[0]` + the
// `primary?.c` guard + the 3-octet spread into
// `lazy.backend.setWorkspaceAccent`. Pins from probe b299_probe.js
// T1-T13 (13/13; Node v24 host-language reimplementation with
// deterministic mocks). The harness additionally logs the per-window
// colors read (the probe's inline chain did not log it — the leg set
// is the harness instrumentation; the «colors:N» legs witness the
// per-window progression the probe pinned via the set legs alone).
//
// The CHAIN-WITNESS is STRUCTURAL: the harness wires the REAL
// observe() (Q0524 DONE — manager_ops.rs) dispatching
// «zen-space-gradient-update» INTO the seam that the REAL
// sync_workspace_accents port fills (the B246 composition precedent —
// the B299 witness closes the observe-seam loop). The log is a plain
// RefCell (all the seams are NON-'static FnOnce/FnMut — the
// B290/B295/B296/B297/B298 pattern).

use std::cell::RefCell;

use rewritten_rust::zen::boosts::manager_ops::observe;
use rewritten_rust::zen::boosts::{sync_workspace_accents, AccentColor};

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног +
// чистоты (синхронные швы — обычный RefCell, new_leg_log).
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, new_leg_log, purity_x1000};

/// A non-primary colour with a valid triple (the fallback candidate).
fn c(r: u8, g: u8, b: u8) -> AccentColor {
    AccentColor {
        c: Some([r, g, b]),
        is_primary: false,
    }
}

/// The primary colour with a valid triple (the find target).
fn primary(r: u8, g: u8, b: u8) -> AccentColor {
    AccentColor {
        c: Some([r, g, b]),
        is_primary: true,
    }
}

/// The MOCKED run — the three seams log their legs (the probe mirror);
/// `windows` is the (browsing_context, colors) list the enumerator
/// yields (the chain resolved HOST-SIDE — the empty vec IS the
/// chain-break result, probe T9).
fn run_mocked(log: &RefCell<Vec<String>>, windows: &[(u64, Vec<AccentColor>)]) {
    sync_workspace_accents(
        |kind| {
            log.borrow_mut().push(format!("enum:{kind}"));
            windows.iter().map(|(bc, _)| *bc).collect()
        },
        |bc| {
            log.borrow_mut().push(format!("colors:{bc}"));
            windows
                .iter()
                .find(|(w, _)| *w == bc)
                .map(|(_, cs)| cs.clone())
                .unwrap_or_default()
        },
        |bc, r, g, b| {
            log.borrow_mut().push(format!("set:{bc}:{r},{g},{b}"));
        },
    );
}

// T1 — the SINGLE-WINDOW path: primary at index 0 → the enum leg +
// the colors read + the set leg (3 legs — the full chain).
#[test]
fn unit_leg_order_single_window() {
    let log = new_leg_log();
    run_mocked(&log, &[(1, vec![primary(255, 0, 0), c(0, 255, 0)])]);
    assert_legs(
        &log,
        &["enum:navigator:browser", "colors:1", "set:1:255,0,0"],
    );
}

// T2 — the primary is NOT first: find takes the FIRST isPrimary
// (index 1 — the later primary does not override).
#[test]
fn behavioral_primary_not_first() {
    let log = new_leg_log();
    run_mocked(
        &log,
        &[(7, vec![c(1, 1, 1), primary(2, 2, 2), primary(3, 3, 3)])],
    );
    assert_legs(&log, &["enum:navigator:browser", "colors:7", "set:7:2,2,2"]);
}

// T3 — NO primary → the `?? colors[0]` fallback (even when
// is_primary is false — the MISSING-field falsy = false is the
// host-resolved carrier shape, probe T3/T3b).
#[test]
fn behavioral_fallback_first_element() {
    let log = new_leg_log();
    run_mocked(&log, &[(3, vec![c(9, 9, 9), c(8, 8, 8)])]);
    assert_legs(&log, &["enum:navigator:browser", "colors:3", "set:3:9,9,9"]);
}

// T4 — empty colors → the set SKIPPED for that window; the LOOP
// CONTINUES (the second window valid — quirk 1).
#[test]
fn behavioral_empty_colors_continues_loop() {
    let log = new_leg_log();
    run_mocked(&log, &[(1, vec![]), (2, vec![primary(5, 5, 5)])]);
    assert_legs(
        &log,
        &[
            "enum:navigator:browser",
            "colors:1",
            "colors:2",
            "set:2:5,5,5",
        ],
    );
}

// T5 — the primary FOUND but c None → the guard SKIPS even when an
// EARLIER colour had c (find already picked — quirk 4, probe T5).
#[test]
fn behavioral_guard_missing_c_skips() {
    let log = new_leg_log();
    run_mocked(
        &log,
        &[(
            4,
            vec![
                c(5, 5, 5),
                AccentColor {
                    c: None,
                    is_primary: true,
                },
            ],
        )],
    );
    assert_legs(&log, &["enum:navigator:browser", "colors:4"]);
}

// T6 — the EMPTY enumerator → the enum leg only, zero sets (quirk 5).
#[test]
fn edge_empty_enumerator_zero_sets() {
    let log = new_leg_log();
    run_mocked(&log, &[]);
    assert_legs(&log, &["enum:navigator:browser"]);
}

// T7 — the MULTI-WINDOW order: the sets ride the enumerator order;
// the empty window skips (quirk 1, probe T7).
#[test]
fn behavioral_multi_window_order() {
    let log = new_leg_log();
    run_mocked(
        &log,
        &[
            (1, vec![primary(1, 1, 1)]),
            (2, vec![primary(2, 2, 2)]),
            (3, vec![]),
        ],
    );
    assert_legs(
        &log,
        &[
            "enum:navigator:browser",
            "colors:1",
            "set:1:1,1,1",
            "colors:2",
            "set:2:2,2,2",
            "colors:3",
        ],
    );
}

// T8 — the «navigator:browser» literal rides VERBATIM into the
// enumerator read (quirk 6, probe T8).
#[test]
fn unit_enumerator_literal_verbatim() {
    let log = new_leg_log();
    run_mocked(&log, &[(1, vec![primary(1, 1, 1)])]);
    let legs = log.borrow();
    assert_eq!(
        legs[0], "enum:navigator:browser",
        "the enumerator literal lost: {:?}",
        legs
    );
}

// T9 — ALL windows invalid (the empty colors — the host-side
// chain-break) → the per-window colors legs ride, ZERO sets (quirk 5
// variant — the windows WERE visited, probe T9).
#[test]
fn behavioral_all_windows_invalid_zero_sets() {
    let log = new_leg_log();
    run_mocked(&log, &[(1, vec![]), (2, vec![])]);
    assert_legs(&log, &["enum:navigator:browser", "colors:1", "colors:2"]);
}

// CHAIN-WITNESS — the REAL observe() (Q0524 DONE) dispatching
// «zen-space-gradient-update» INTO the seam that the REAL
// sync_workspace_accents port fills: the subject rides unused for
// the gradient topic; the size-override seam stays silent; the set
// leg rides through BOTH ports (the B246 composition precedent).
#[test]
fn chain_witness_real_observe_composition() {
    let log = new_leg_log();
    observe(
        7,
        "zen-space-gradient-update",
        |_| {
            log.borrow_mut().push("size-override".to_string());
        },
        || {
            // The REAL B299 port composed into the observe seam.
            sync_workspace_accents(
                |kind| {
                    log.borrow_mut().push(format!("enum:{kind}"));
                    vec![42]
                },
                |bc| {
                    log.borrow_mut().push(format!("colors:{bc}"));
                    vec![AccentColor {
                        c: Some([10, 20, 30]),
                        is_primary: true,
                    }]
                },
                |bc, r, g, b| {
                    log.borrow_mut().push(format!("set:{bc}:{r},{g},{b}"));
                },
            );
        },
    );
    assert_legs(
        &log,
        &["enum:navigator:browser", "colors:42", "set:42:10,20,30"],
    );
}

// T11 — the PURITY: the T1 matrix ×1000 — identical legs.
#[test]
fn purity_1000_full_sequence() {
    let legs = purity_x1000(|| {
        let log = new_leg_log();
        run_mocked(&log, &[(1, vec![primary(255, 0, 0), c(0, 255, 0)])]);
        log.into_inner()
    });
    assert_eq!(legs.len(), 3);
    assert_eq!(legs[0], "enum:navigator:browser");
    assert_eq!(legs[2], "set:1:255,0,0");
}
