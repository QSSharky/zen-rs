// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get pinnedTabsContainer()` —
// `src/zen/spaces/ZenSpaceManager.mjs:302` (Q2640): the gate +
// fallback container. Pins from probe b123_probe.js P1 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::{pinned_tabs_container, workspace_enabled};

#[test]
fn unit_gate_leg1_disabled_fallback() {
    // P1a: workspaces disabled — the fallback element fires.
    let calls = std::cell::Cell::new(0_usize);
    let got = pinned_tabs_container(
        false,
        true,
        |id| {
            calls.set(calls.get() + 1);
            assert_eq!(id, "pinned-tabs-container");
            Some(100)
        },
        None,
    );
    assert_eq!(got, Some(100));
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_gate_leg2_no_strip_fallback() {
    // P1b: enabled but the strip uninitialized — the fallback.
    let fired = std::cell::Cell::new(false);
    let got = pinned_tabs_container(
        true,
        false,
        |id| {
            fired.set(true);
            assert_eq!(id, "pinned-tabs-container");
            Some(100)
        },
        Some(200),
    );
    assert_eq!(got, Some(100));
    assert!(fired.get());
}

#[test]
fn unit_good_active_container() {
    // P1c: enabled + initialized — the active element's container;
    // the fallback seam must NOT fire (the gate passed).
    let fired = std::cell::Cell::new(false);
    let got = pinned_tabs_container(
        true,
        true,
        |_| {
            fired.set(true);
            Some(999)
        },
        Some(200),
    );
    assert_eq!(got, Some(200));
    assert!(!fired.get());
}

#[test]
fn unit_no_active_element_undefined() {
    // P1d: the `?.` — no active element yields undefined (None).
    let got = pinned_tabs_container(true, true, |_| Some(999), None);
    assert_eq!(got, None);
}

#[test]
fn unit_literal_verbatim_hyphenated() {
    // P1e: the fallback id is the VERBATIM "pinned-tabs-container"
    // — WITH hyphens (contrast the no-hyphen attribute literals of
    // the ZenSpace getters); the value witness pins the spelling.
    let mut received = String::new();
    pinned_tabs_container(
        false,
        true,
        |id| {
            received = id.to_string();
            None
        },
        None,
    );
    assert_eq!(received, "pinned-tabs-container");
    assert!(received.contains('-'));
}

#[test]
fn unit_short_circuit_first_leg() {
    // P1f: the `||` SHORT-CIRCUITS — both legs false: the fallback
    // fires EXACTLY once (the active leg is never consulted).
    let calls = std::cell::Cell::new(0_usize);
    let got = pinned_tabs_container(
        false,
        false,
        |id| {
            calls.set(calls.get() + 1);
            assert_eq!(id, "pinned-tabs-container");
            Some(100)
        },
        Some(200),
    );
    assert_eq!(got, Some(100));
    assert_eq!(calls.get(), 1);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference (ZenSpaceManager.mjs:303-306): explicit
    // nested branches.
    let reference = |enabled: bool, strip: bool, active: Option<u64>| -> Option<u64> {
        if !enabled {
            return Some(100);
        }
        if !strip {
            return Some(100);
        }
        active
    };
    for enabled in [false, true] {
        for strip in [false, true] {
            for active in [None, Some(200_u64)] {
                let got = pinned_tabs_container(enabled, strip, |_| Some(100), active);
                assert_eq!(got, reference(enabled, strip, active));
            }
        }
    }
}

#[test]
fn family_gate_feeder_is_q2677() {
    // P6a: the gate's first leg IS workspaceEnabled (Q2677, B122) —
    // end-to-end: the Q2677 fact routes the container choice.
    let enabled_open = workspace_enabled(true, false);
    assert_eq!(
        pinned_tabs_container(enabled_open, true, |_| Some(100), Some(200)),
        Some(200)
    );
    let disabled = workspace_enabled(false, false);
    assert_eq!(
        pinned_tabs_container(disabled, true, |_| Some(100), Some(200)),
        Some(100)
    );
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical routing for fixed legs.
    for i in 0..1000 {
        let enabled = i % 2 == 0;
        assert_eq!(
            pinned_tabs_container(enabled, true, |_| Some(100), Some(200)),
            if enabled { Some(200) } else { Some(100) },
            "i={i}"
        );
    }
}

#[test]
fn security_no_surface() {
    // The domain is bools + Option<u64> + seam: the literal id is
    // fixed by the port (a hostile seam receives exactly
    // "pinned-tabs-container"); the routing is total (every input
    // pair has a defined result).
    for enabled in [false, true] {
        for strip in [false, true] {
            for active in [None, Some(u64::MAX)] {
                let _ = pinned_tabs_container(
                    enabled,
                    strip,
                    |id| {
                        assert_eq!(id, "pinned-tabs-container");
                        None
                    },
                    active,
                );
            }
        }
    }
}
