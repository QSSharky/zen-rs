// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B255 (2026-12-27): backs queue Q0773 checkForWelcomePage -- original
// src/zen/common/modules/ZenStartup.mjs:188 (method body :188-220).
// Ground truth: probe b255_probe.js 7/7 (this file backs pins
// P1.1-P1.7). Size 33 -- the body has NO switch/match (two early-
// return gate-ifs + one compound if/else): the GOAL section 3
// per-branch rule names switch/match branches ONLY, so the floor-7
// set stands alone (the B254 shape; t7 adds the 16-combination gate
// matrix). The pins fold 1:1 (the headless short-circuit write, the
// kiosk silent return, the first-run welcome path with the || short-
// circuit, the seen-and-not-always update-animation path, the
// alwaysShow override, the VERBATIM literals, the gate matrix).
// State: plain &RefCell witness -- the seams (get_bool_pref FnMut,
// set_string_pref FnMut, the FnOnce write/load/update) are consumed
// INSIDE the call (NO 'static bound), so the closures borrow the
// witness directly (the B246 t4 pattern; run_port -- the EIGHTH
// confirmation, E0700 did not recur). Canonical name:
// check_for_welcome_page is unique repo-wide (verified at design
// time -- grep 0 hits; the B243 lesson); the common-level re-export
// is collision-free (no NOTE needed -- unlike observe, B254).
#![forbid(unsafe_code)]
use rewritten_rust::zen::common::{
    check_for_welcome_page, WELCOME_SCREEN_ALWAYS_SHOW_PREF, WELCOME_SCREEN_SEEN_PREF,
};
use std::cell::RefCell;

struct Witness {
    events: Vec<String>,
    seen: bool,
    always_show: bool,
}

fn witness(seen: bool, always_show: bool) -> RefCell<Witness> {
    RefCell::new(Witness {
        events: Vec::new(),
        seen,
        always_show,
    })
}

/// Runs the port once against a shared witness; the seams are
/// BUILT HERE and consumed by the call (the B248-B254 run_port
/// pattern; the B246 &RefCell shape -- no owned clones required).
fn run_port(
    w: &RefCell<Witness>,
    moz_headless: bool,
    kiosk: bool,
    app_build_id: &str,
    app_version: &str,
) {
    check_for_welcome_page(
        moz_headless,
        |key, value| {
            w.borrow_mut()
                .events
                .push(format!("write_bool:{key}:{value}"));
        },
        kiosk,
        |key, default| {
            let value = if key == WELCOME_SCREEN_SEEN_PREF {
                w.borrow().seen
            } else {
                w.borrow().always_show
            };
            w.borrow_mut()
                .events
                .push(format!("read:{key}:{default}->{value}"));
            value
        },
        |key, value| {
            w.borrow_mut()
                .events
                .push(format!("write_str:{key}:{value}"));
        },
        app_build_id,
        app_version,
        |url| {
            w.borrow_mut().events.push(format!("load:{url}"));
        },
        || {
            w.borrow_mut().events.push("update_anim".to_string());
        },
    );
}

const BUILD_ID: &str = "b123";
const VERSION: &str = "v456";

#[test]
fn t1_headless_short_circuit_write() {
    // P1.1: MOZ_HEADLESS truthy -> the :191 branch fires FIRST
    // (source order :191 before the kiosk gate :197): setBoolPref
    // (SEEN, true) ONCE, then the early return -- NOTHING else
    // fires (kiosk=true here on purpose: the headless branch wins
    // regardless).
    let w = witness(false, false);
    run_port(&w, true, true, BUILD_ID, VERSION);
    let log = w.borrow();
    assert_eq!(log.events.len(), 1);
    assert_eq!(log.events[0], "write_bool:zen.welcome-screen.seen:true");
}

#[test]
fn t2_kiosk_silent_return() {
    // P1.2: headless falsy + kiosk truthy -> the :197 branch
    // returns SILENTLY: zero events -- the SEEN pref is NOT marked
    // (kiosk never writes) and the :201 reads NEVER run (seen=true
    // and always_show=true on purpose: the gate precedes the reads).
    let w = witness(true, true);
    run_port(&w, false, true, BUILD_ID, VERSION);
    let log = w.borrow();
    assert_eq!(log.events.len(), 0);
}

#[test]
fn t3_first_run_welcome_path() {
    // P1.3: headless/kiosk falsy + seen=false -> the :200 gate
    // fires on its FIRST leg (!false = true): the || SHORT-CIRCUITS
    // -- always_show=true is NEVER read (the read count is ONE).
    // The write branch: setBoolPref(SEEN, true), setStringPref
    // last-build-id, setStringPref last-version, loadSubScript --
    // FIVE events in source order; NO update_anim.
    let w = witness(false, true);
    run_port(&w, false, false, BUILD_ID, VERSION);
    let log = w.borrow();
    assert_eq!(log.events.len(), 5);
    assert_eq!(log.events[0], "read:zen.welcome-screen.seen:false->false");
    assert_eq!(log.events[1], "write_bool:zen.welcome-screen.seen:true");
    assert_eq!(log.events[2], "write_str:zen.updates.last-build-id:b123");
    assert_eq!(log.events[3], "write_str:zen.updates.last-version:v456");
    assert_eq!(
        log.events[4],
        "load:chrome://browser/content/zen-components/ZenWelcome.mjs"
    );
}

#[test]
fn t4_seen_not_always_update_animation() {
    // P1.4: seen=true + always_show=false -> the gate's first leg
    // is false (!true), the SECOND leg RUNS (no short-circuit: TWO
    // reads), answers false -> the ELSE branch:
    // createUpdateAnimation ONCE (fire-and-forget -- the promise
    // DISCARDS; the B252 doc records the caller discard); ZERO
    // writes, NO script load.
    let w = witness(true, false);
    run_port(&w, false, false, BUILD_ID, VERSION);
    let log = w.borrow();
    assert_eq!(log.events.len(), 3);
    assert_eq!(log.events[0], "read:zen.welcome-screen.seen:false->true");
    assert_eq!(
        log.events[1],
        "read:zen.welcome-screen.always-show:false->false"
    );
    assert_eq!(log.events[2], "update_anim");
}

#[test]
fn t5_always_show_overrides_seen() {
    // P1.5: seen=true + always_show=true -> the || SECOND leg
    // (true) fires the gate DESPITE seen (the override quirk): the
    // WRITE branch runs (two reads + four write/load events), NO
    // update_anim.
    let w = witness(true, true);
    run_port(&w, false, false, BUILD_ID, VERSION);
    let log = w.borrow();
    assert_eq!(log.events.len(), 6);
    assert_eq!(log.events[0], "read:zen.welcome-screen.seen:false->true");
    assert_eq!(
        log.events[1],
        "read:zen.welcome-screen.always-show:false->true"
    );
    assert_eq!(
        log.events[5],
        "load:chrome://browser/content/zen-components/ZenWelcome.mjs"
    );
}

#[test]
fn t6_verbatim_literals() {
    // P1.6: the literals are VERBATIM: the two NAMED consts
    // (:189-190 -- the B240 named-const form: port-owned consts)
    // equal the JS strings exactly; the INLINE literals ride
    // verbatim in the events (:206 build-id key, :210 version key,
    // :214 the chrome:// URL); the get default is the literal
    // false and the set value the literal true.
    assert_eq!(WELCOME_SCREEN_SEEN_PREF, "zen.welcome-screen.seen");
    assert_eq!(
        WELCOME_SCREEN_ALWAYS_SHOW_PREF,
        "zen.welcome-screen.always-show"
    );
    let w = witness(false, false);
    run_port(&w, false, false, BUILD_ID, VERSION);
    let log = w.borrow();
    assert_eq!(log.events.len(), 5);
    assert!(log
        .events
        .iter()
        .any(|e| e == "read:zen.welcome-screen.seen:false->false"));
    assert!(log
        .events
        .iter()
        .any(|e| e == "write_str:zen.updates.last-build-id:b123"));
    assert!(log
        .events
        .iter()
        .any(|e| e == "write_str:zen.updates.last-version:v456"));
    assert!(log
        .events
        .iter()
        .any(|e| { e == "load:chrome://browser/content/zen-components/ZenWelcome.mjs" }));
}

#[test]
fn t7_gate_matrix_16_combinations() {
    // P1.7: the full 2x2x2x2 gate matrix (headless x kiosk x seen
    // x always_show) -- 16 combinations, the JS branch semantics
    // per combination:
    //   headless             -> [write_bool] only
    //   else kiosk           -> [] silent
    //   else (!seen || always) -> [reads, write_bool, write_str x2, load]
    //   else                 -> [reads x2, update_anim]
    for &headless in &[false, true] {
        for &kiosk in &[false, true] {
            for &seen in &[false, true] {
                for &always in &[false, true] {
                    let w = witness(seen, always);
                    run_port(&w, headless, kiosk, BUILD_ID, VERSION);
                    let log = w.borrow();
                    let ev = &log.events;
                    if headless {
                        assert_eq!(ev.len(), 1, "headless {seen}/{always}");
                        assert_eq!(ev[0], "write_bool:zen.welcome-screen.seen:true");
                    } else if kiosk {
                        assert_eq!(ev.len(), 0, "kiosk {seen}/{always}");
                    } else if !seen || always {
                        let reads = if seen { 2 } else { 1 };
                        assert_eq!(ev.len(), reads + 4, "gate {seen}/{always}");
                        assert_eq!(
                            ev[ev.len() - 1],
                            "load:chrome://browser/content/zen-components/ZenWelcome.mjs"
                        );
                        assert!(ev
                            .iter()
                            .any(|e| e == "write_bool:zen.welcome-screen.seen:true"));
                        assert!(!ev.iter().any(|e| e == "update_anim"));
                    } else {
                        assert_eq!(ev.len(), 3, "else {seen}/{always}");
                        assert_eq!(ev[2], "update_anim");
                    }
                }
            }
        }
    }
}
