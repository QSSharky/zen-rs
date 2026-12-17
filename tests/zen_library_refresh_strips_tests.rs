// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#refreshStrips(uuids = null)` —
// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:398`
// (Q1735 — size 6): `if (this.#landing) { return; }
// this.#fillStrips(true, uuids);` — the LANDING GUARD + the
// VERBATIM rebuild=true literal. Citation:
// ZenLibrarySpacesSection.mjs:398 — the queue row Q1735 (own line,
// exact, no range). Pins from probe b211_probe.js P5 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::refresh_strips;
use std::cell::RefCell;

/// The IN-TEST reference — an independent guard model.
fn ref_refresh(seen: &mut Vec<String>, landing: bool, uuids: Option<u64>) {
    // JS: if (landing) return; fillStrips(true, uuids).
    if !landing {
        seen.push(format!(
            "fill:true,{}",
            match uuids {
                Some(value) => value.to_string(),
                None => "null".to_string(),
            }
        ));
    }
}

#[test]
fn unit_landing_silent() {
    // P5: the landing guard — landing=true runs ZERO legs (the
    // fill seam never fires).
    let calls = std::cell::Cell::new(0);
    refresh_strips(true, None, |_, _| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 0);
}

#[test]
fn unit_rebuild_true_verbatim() {
    // P5: the rebuild argument is the VERBATIM true literal (NOT
    // false — DISTINCT from the on_library_opening call site).
    let rebuild = std::cell::Cell::new(false);
    refresh_strips(false, None, |value, _| rebuild.set(value));
    assert!(rebuild.get());
}

#[test]
fn unit_uuids_null_default() {
    // P5: the `uuids = null` DEFAULT PARAMETER — None forwards as
    // None (the seam receives the None).
    let uuids = RefCell::new(Some(99u64));
    refresh_strips(false, None, |_, value| *uuids.borrow_mut() = value);
    assert_eq!(*uuids.borrow(), None);
}

#[test]
fn unit_uuids_forward() {
    // P5: a present uuids handle forwards verbatim.
    let seen = std::cell::Cell::new(0);
    refresh_strips(false, Some(9), |_, value| {
        if let Some(value) = value {
            seen.set(value);
        }
    });
    assert_eq!(seen.get(), 9);
}

#[test]
fn unit_fill_runs_once_when_not_landing() {
    // The fill leg runs EXACTLY once under landing=false.
    let calls = std::cell::Cell::new(0);
    refresh_strips(false, Some(1), |_, _| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_security_extreme_uuid_no_panic() {
    // Security pin: the extreme uuid handle forwards cleanly.
    let seen = std::cell::Cell::new(0);
    refresh_strips(false, Some(u64::MAX), |_, value| {
        if let Some(value) = value {
            seen.set(value);
        }
    });
    assert_eq!(seen.get(), u64::MAX);
}

#[test]
fn unit_repeated_calls_independent() {
    // The port carries no state — landing=false twice runs the
    // fill leg twice; landing=true interleaved stays silent.
    let calls = std::cell::Cell::new(0);
    refresh_strips(false, None, |_, _| calls.set(calls.get() + 1));
    refresh_strips(true, None, |_, _| calls.set(calls.get() + 1));
    refresh_strips(false, Some(2), |_, _| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 2);
}

#[test]
fn family_pair_guard_silence_shape() {
    // Family pin: the guard-silence family — the B210
    // on_load_boost_click handler runs NO legs on a falsy import
    // result (None guard); this port runs NO legs under the
    // landing guard (witness: both ports short-circuit to silence
    // on their guard condition, then run their legs).
    let clicks = std::cell::Cell::new(0);
    rewritten_rust::zen::boosts::on_load_boost_click(
        None,
        |v| clicks.set(clicks.get() + v),
        || (),
        || (),
    );
    assert_eq!(clicks.get(), 0);
    let strips = std::cell::Cell::new(0);
    refresh_strips(true, None, |_, _| strips.set(strips.get() + 1));
    assert_eq!(strips.get(), 0);
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift (the i%4 spread covers
    // both guard states AND both uuid shapes).
    for i in 0..1000 {
        let landing = i % 2 == 0;
        let uuids = if i % 4 < 2 { None } else { Some(i as u64) };
        let mut expect = Vec::new();
        ref_refresh(&mut expect, landing, uuids);
        let seen = RefCell::new(Vec::new());
        refresh_strips(landing, uuids, |rebuild, value| {
            seen.borrow_mut().push(format!(
                "fill:{},{}",
                rebuild,
                match value {
                    Some(v) => v.to_string(),
                    None => "null".to_string(),
                }
            ));
        });
        assert_eq!(*seen.borrow(), expect, "case {i}");
    }
}
