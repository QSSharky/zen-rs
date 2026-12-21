// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Integration-phase LAYER 3 tests — the pref group 4 adapters
// (src/host/pref_facts.rs): the boolean-pref ambient. The adapter
// SERVES recorded oracle answers as the seams the ports take (the
// shapes VERIFIED at the call sites — the INTEGRATION-6 lesson);
// these tests witness the wiring END-TO-END: adapter -> DONE port
// -> recorded/expected observable. Witness pins: the name-only
// miss -> false (RECORDED — the JS no-default leg throws, the
// port shape answers bool); the default shape miss -> the
// CALLER-SUPPLIED default (the JS getBoolPref(name, default)
// semantics — the default argument rides the PORT); the set leg
// IS LIVE (a later get HITS — the JS prefs Map semantics) + the
// action log (the name VERBATIM); the END-TO-END: the media
// round-trip (enable -> enabled over the SAME pref key — probe
// E4; the key literal «zen.library.media.enabled» rides the PORT,
// media.rs:47 module-private const).

use rewritten_rust::host::pref_facts::{PrefAction, PrefAmbient};
use rewritten_rust::zen::library::sections::media::{enable, enabled};

#[test]
fn get_bool_pref_hit_and_miss() {
    // The name-only shape: the recorded hit; the UNKNOWN miss ->
    // false (RECORDED default).
    let amb = PrefAmbient::new();
    amb.record_pref("zen.test.flag", true);
    let seam = amb.get_bool_pref_seam();
    assert!(seam("zen.test.flag"), "the hit leg");
    assert!(!seam("zen.unknown"), "the miss leg — false RECORDED");
}

#[test]
fn get_bool_pref_default_leg() {
    // The default shape: the UNKNOWN pref -> the CALLER-SUPPLIED
    // default (the JS getBoolPref(name, default)); the recorded
    // hit TAKES PRIORITY over the default.
    let amb = PrefAmbient::new();
    amb.record_pref("zen.set.flag", true);
    let seam = amb.get_bool_pref_default_seam();
    assert!(seam("zen.set.flag", false), "the hit wins over default");
    assert!(seam("zen.missing.flag", true), "the miss -> default");
    assert!(!seam("zen.missing.flag", false), "the other default");
}

#[test]
fn set_bool_pref_live_write_and_log() {
    // The LIVE prefs semantics: the set leg WRITES the table (a
    // later get HITS) AND records the action (the name VERBATIM).
    let amb = PrefAmbient::new();
    let set = amb.set_bool_pref_seam();
    set("zen.live.flag", true);
    assert!(
        amb.get_bool_pref_seam()("zen.live.flag"),
        "the write IS LIVE — a later get HITS"
    );
    assert_eq!(
        amb.values().get("zen.live.flag"),
        Some(&true),
        "the table snapshot"
    );
    assert_eq!(
        amb.actions(),
        vec![PrefAction::SetBoolPref {
            name: "zen.live.flag".to_owned(),
            value: true,
        }],
        "the action log — the name VERBATIM"
    );
}

#[test]
fn actions_order_is_the_observable() {
    // The write ORDER across the names.
    let amb = PrefAmbient::new();
    let set = amb.set_bool_pref_seam();
    set("a", true);
    set("b", false);
    set("a", false);
    assert_eq!(
        amb.actions(),
        vec![
            PrefAction::SetBoolPref {
                name: "a".to_owned(),
                value: true,
            },
            PrefAction::SetBoolPref {
                name: "b".to_owned(),
                value: false,
            },
            PrefAction::SetBoolPref {
                name: "a".to_owned(),
                value: false,
            },
        ],
        "the call order IS the observable"
    );
}

#[test]
fn media_round_trip_end_to_end() {
    // The probe-E4 round-trip END-TO-END: the media enable setter
    // writes the SAME key the enabled getter reads (the port-owned
    // VERBATIM literal «zen.library.media.enabled» — media.rs:47);
    // the adapter seam serves BOTH legs; the LIVE write makes the
    // getter answer true; the fresh ambient answers the default
    // false (media.rs:62 — getBoolPref(ENABLED_PREF, false)).
    let amb = PrefAmbient::new();
    let get_seam = amb.get_bool_pref_default_seam();
    assert!(!enabled(get_seam), "the fresh ambient — the default leg");
    let set_seam = amb.set_bool_pref_seam();
    enable(set_seam);
    let get_seam2 = amb.get_bool_pref_default_seam();
    assert!(enabled(get_seam2), "the round-trip — the LIVE write hits");
    assert_eq!(
        amb.actions(),
        vec![PrefAction::SetBoolPref {
            name: "zen.library.media.enabled".to_owned(),
            value: true,
        }],
        "the key literal VERBATIM (the port-owned domain)"
    );
}

#[test]
fn clear_resets() {
    // The reset leg (the table AND the log — the next run starts
    // empty).
    let amb = PrefAmbient::new();
    amb.record_pref("x", true);
    amb.set_bool_pref_seam()("y", false);
    amb.clear();
    assert!(amb.values().is_empty(), "the table reset");
    assert!(amb.actions().is_empty(), "the log reset");
    assert!(!amb.get_bool_pref_seam()("x"), "the recorded value gone");
}
