// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: the `addEventListener` registrations
// of the ZenSpace guard block — `src/zen/spaces/ZenSpace.mjs:185`
// (Q2526), `src/zen/spaces/ZenSpace.mjs:206` (Q2527),
// `src/zen/spaces/ZenSpace.mjs:214` (Q2528),
// `src/zen/spaces/ZenSpace.mjs:329` (Q2530): ONE
// enum-dispatch port (the boosts share_dialog precedent). Pins
// from probe b120_probe.js P1-P3/P5/P7/P8 (Node v24
// host-language reimplementation with recording harness; NOT
// original-code runs).
use rewritten_rust::zen::spaces::{
    add_event_listener, has_pinned_tabs, tab_pin_callback, SpaceEventEffect, SpaceEventSite,
};

fn reference_dispatch(site: SpaceEventSite, has_pinned: bool) -> SpaceEventEffect {
    // Independent test reference for the four guard blocks
    // (ZenSpace.mjs:186-188, :207-210, :215-217, :330-332):
    // explicit nested branches instead of the match arms.
    match site {
        SpaceEventSite::IndicatorNameDblclick => {
            if has_pinned {
                if true {
                    return SpaceEventEffect::StopPropagation;
                }
            }
            SpaceEventEffect::None
        }
        SpaceEventSite::IndicatorIconDblclick => {
            if !has_pinned {
                return SpaceEventEffect::StopPropagationAndChangeIcon;
            }
            SpaceEventEffect::None
        }
        SpaceEventSite::IndicatorClick { button } => {
            if has_pinned {
                if button == 0 {
                    return SpaceEventEffect::StopPropagationAndTogglePins;
                }
            }
            SpaceEventEffect::None
        }
        SpaceEventSite::TabClose { target_pinned } => {
            if target_pinned {
                return SpaceEventEffect::TabPinCallback;
            }
            SpaceEventEffect::None
        }
    }
}

// ---- Q2526 (:185) indicatorName dblclick — the rename guard ----

#[test]
fn unit_dblclick_name_pinned_stops() {
    // P1a: pinned tabs PREVENT RENAMING — stopPropagation fires.
    assert_eq!(
        add_event_listener(SpaceEventSite::IndicatorNameDblclick, true),
        SpaceEventEffect::StopPropagation
    );
}

#[test]
fn unit_dblclick_name_unpinned_silent() {
    // P1b: no pinned tabs — the rename proceeds (no stop).
    assert_eq!(
        add_event_listener(SpaceEventSite::IndicatorNameDblclick, false),
        SpaceEventEffect::None
    );
}

// ---- Q2527 (:206) icon dblclick — the icon-change guard ----

#[test]
fn unit_dblclick_icon_pinned_early_return() {
    // P2a: pinned tabs → EARLY return — NOTHING fires (not even
    // the stop; the return precedes it).
    assert_eq!(
        add_event_listener(SpaceEventSite::IndicatorIconDblclick, true),
        SpaceEventEffect::None
    );
}

#[test]
fn unit_dblclick_icon_unpinned_composite() {
    // P2b: no pinned tabs — stop + changeWorkspaceIcon (the
    // composite effect, :209-210).
    assert_eq!(
        add_event_listener(SpaceEventSite::IndicatorIconDblclick, false),
        SpaceEventEffect::StopPropagationAndChangeIcon
    );
}

// ---- Q2528 (:214) indicator click — the pins-toggle guard ----

#[test]
fn unit_click_pinned_left_button_toggles() {
    // P3a: pinned tabs + primary button (0) — stop + toggle.
    assert_eq!(
        add_event_listener(SpaceEventSite::IndicatorClick { button: 0 }, true),
        SpaceEventEffect::StopPropagationAndTogglePins
    );
}

#[test]
fn unit_click_pinned_right_button_silent() {
    // P3b: pinned tabs but button !== 0 — nothing fires.
    assert_eq!(
        add_event_listener(SpaceEventSite::IndicatorClick { button: 2 }, true),
        SpaceEventEffect::None
    );
}

#[test]
fn unit_click_unpinned_silent() {
    // P3c: no pinned tabs — nothing fires (the first conjunct).
    assert_eq!(
        add_event_listener(SpaceEventSite::IndicatorClick { button: 0 }, false),
        SpaceEventEffect::None
    );
}

#[test]
fn unit_click_button_strict_zero_domain() {
    // P3d/P8: `event.button === 0` is STRICT — every non-zero
    // button (1, 2, 3, u32::MAX) is silent; only 0 passes.
    for button in [1_u32, 2, 3, u32::MAX] {
        assert_eq!(
            add_event_listener(SpaceEventSite::IndicatorClick { button }, true),
            SpaceEventEffect::None,
            "button={button}"
        );
    }
    assert_eq!(
        add_event_listener(SpaceEventSite::IndicatorClick { button: 0 }, true),
        SpaceEventEffect::StopPropagationAndTogglePins
    );
}

// ---- Q2530 (:329) TabClose — the pinned-target guard ----

#[test]
fn unit_tab_close_pinned_target_fires_callback() {
    // P5a: a PINNED target — the tabPinCallback effect fires.
    assert_eq!(
        add_event_listener(
            SpaceEventSite::TabClose {
                target_pinned: true
            },
            false
        ),
        SpaceEventEffect::TabPinCallback
    );
}

#[test]
fn unit_tab_close_normal_target_silent() {
    // P5b: a normal target — nothing fires. (The has_pinned_tabs
    // fact is IRRELEVANT here — the TabClose guard reads the
    // TARGET, not the indicator; the parameter-passing witness.)
    assert_eq!(
        add_event_listener(
            SpaceEventSite::TabClose {
                target_pinned: false
            },
            true
        ),
        SpaceEventEffect::None
    );
    assert_eq!(
        add_event_listener(
            SpaceEventSite::TabClose {
                target_pinned: false
            },
            false
        ),
        SpaceEventEffect::None
    );
}

// ---- reference equivalence ----

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The dispatch and the independent reference agree across the
    // whole probed domain (4 sites × guard facts × buttons).
    for site in [
        SpaceEventSite::IndicatorNameDblclick,
        SpaceEventSite::IndicatorIconDblclick,
        SpaceEventSite::IndicatorClick { button: 0 },
        SpaceEventSite::IndicatorClick { button: 1 },
        SpaceEventSite::IndicatorClick { button: 2 },
        SpaceEventSite::TabClose {
            target_pinned: true,
        },
        SpaceEventSite::TabClose {
            target_pinned: false,
        },
    ] {
        for has_pinned in [false, true] {
            assert_eq!(
                add_event_listener(site, has_pinned),
                reference_dispatch(site, has_pinned),
                "site={site:?} has_pinned={has_pinned}"
            );
        }
    }
}

// ---- family pins ----

#[test]
fn family_guard_fact_is_q2533() {
    // P7a: the guard fact IS hasPinnedTabs (Q2533) — the getter's
    // output feeds the dispatch's parameter. End-to-end: the
    // attribute present → the guards fire.
    let pinned = has_pinned_tabs(|attr| {
        assert_eq!(attr, "haspinnedtabs");
        true
    });
    assert!(pinned);
    assert_eq!(
        add_event_listener(SpaceEventSite::IndicatorNameDblclick, pinned),
        SpaceEventEffect::StopPropagation
    );
    let unpinned = has_pinned_tabs(|_| false);
    assert!(!unpinned);
    assert_eq!(
        add_event_listener(SpaceEventSite::IndicatorNameDblclick, unpinned),
        SpaceEventEffect::None
    );
}

#[test]
fn family_tab_close_effect_is_q2529() {
    // P7b: the TabClose effect IS tabPinCallback (Q2529) — which
    // calls checkPinsExistence. End-to-end: pinned target → the
    // callback → the existence check.
    let checks = std::cell::Cell::new(0_usize);
    let effect = add_event_listener(
        SpaceEventSite::TabClose {
            target_pinned: true,
        },
        false,
    );
    assert_eq!(effect, SpaceEventEffect::TabPinCallback);
    if effect == SpaceEventEffect::TabPinCallback {
        tab_pin_callback(|| checks.set(checks.get() + 1));
    }
    assert_eq!(checks.get(), 1);
    // The normal target: the callback NEVER fires.
    let effect2 = add_event_listener(
        SpaceEventSite::TabClose {
            target_pinned: false,
        },
        false,
    );
    assert_eq!(effect2, SpaceEventEffect::None);
    assert_eq!(checks.get(), 1);
}

#[test]
fn purity_repeated_calls_identical() {
    // P8: 1000 repeated calls — identical effects (pure guards).
    for _ in 0..1000 {
        assert_eq!(
            add_event_listener(SpaceEventSite::IndicatorClick { button: 0 }, true),
            SpaceEventEffect::StopPropagationAndTogglePins
        );
        assert_eq!(
            add_event_listener(
                SpaceEventSite::TabClose {
                    target_pinned: false
                },
                false
            ),
            SpaceEventEffect::None
        );
    }
}

#[test]
fn security_no_surface() {
    // The domain is an enum + bool: hostile site data cannot be
    // forged (the enum is exhaustive); the guards are total; every
    // input pair has a defined effect.
    for site in [
        SpaceEventSite::IndicatorNameDblclick,
        SpaceEventSite::IndicatorIconDblclick,
        SpaceEventSite::IndicatorClick { button: u32::MAX },
        SpaceEventSite::TabClose {
            target_pinned: true,
        },
    ] {
        let _ = add_event_listener(site, true);
        let _ = add_event_listener(site, false);
    }
}
