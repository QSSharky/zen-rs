// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room units under test: `updated(changedProperties)` —
// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:187-197`
// (Q1543): the update hook (the downloads lifecycle family). Pins
// from probe b320_probe.js (32/32 — Node v24 host-language
// reimplementation).
use rewritten_rust::zen::library::sections::downloads_lifecycle::updated;
use std::cell::RefCell;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_super_first_carrier_verbatim() {
    // UP1: the super leg fires FIRST with the changedProperties
    // carrier VERBATIM; the empty visible list runs NO other leg.
    let seen = RefCell::new(Vec::<u64>::new());
    updated(
        |p: u64| seen.borrow_mut().push(p),
        77,
        &[],
        |_: u64| true,
        |_: u64| false,
        |_: u64| {},
        |_: u64| Ok(()),
        |_: String| {},
    );
    assert_eq!(seen.borrow().as_slice(), [77u64]);
}

#[test]
fn unit_loop_order_and_gate() {
    // UP2: the sweep keeps the visible order; the succeeded gate
    // skips the second download.
    let calls = RefCell::new(Vec::<&'static str>::new());
    updated(
        |_: u64| {},
        0,
        &[3, 8],
        |d: u64| d == 3,
        |_: u64| false,
        |_: u64| calls.borrow_mut().push("add"),
        |_: u64| {
            calls.borrow_mut().push("ref");
            Ok(())
        },
        |_: String| {},
    );
    assert_eq!(calls.borrow().as_slice(), ["add", "ref"]);
}

#[test]
fn unit_add_before_refresh() {
    // UP3: the set-write leg PRECEDES the refresh leg.
    let calls = RefCell::new(Vec::<&'static str>::new());
    updated(
        |_: u64| {},
        0,
        &[4],
        |_: u64| true,
        |_: u64| false,
        |_: u64| calls.borrow_mut().push("add"),
        |_: u64| {
            calls.borrow_mut().push("ref");
            Ok(())
        },
        |_: String| {},
    );
    assert_eq!(calls.borrow().as_slice(), ["add", "ref"]);
}

#[test]
fn unit_failed_download_skipped() {
    // UP4: the succeeded gate false — NO add, NO refresh.
    let calls = RefCell::new(Vec::<&'static str>::new());
    updated(
        |_: u64| {},
        0,
        &[5],
        |_: u64| false,
        |_: u64| false,
        |_: u64| calls.borrow_mut().push("add"),
        |_: u64| {
            calls.borrow_mut().push("ref");
            Ok(())
        },
        |_: String| {},
    );
    assert!(calls.borrow().is_empty());
}

#[test]
fn unit_refreshed_skipped() {
    // UP5: the set-membership gate true — NO add, NO refresh.
    let calls = RefCell::new(Vec::<&'static str>::new());
    updated(
        |_: u64| {},
        0,
        &[6],
        |_: u64| true,
        |_: u64| true,
        |_: u64| calls.borrow_mut().push("add"),
        |_: u64| {
            calls.borrow_mut().push("ref");
            Ok(())
        },
        |_: String| {},
    );
    assert!(calls.borrow().is_empty());
}

#[test]
fn unit_add_survives_refresh_failure() {
    // UP6 QUIRK: the refresh leg Err — the console-error leg
    // fires with the message; the add leg ALREADY fired (the set
    // membership survives the failure — no retry later).
    let calls = RefCell::new(Vec::<String>::new());
    updated(
        |_: u64| {},
        0,
        &[7],
        |_: u64| true,
        |_: u64| false,
        |_: u64| calls.borrow_mut().push("add".to_string()),
        |_: u64| Err("boom".to_string()),
        |e: String| calls.borrow_mut().push(format!("err:{}", e)),
    );
    assert_eq!(calls.borrow().as_slice(), ["add", "err:boom"]);
}

#[test]
fn unit_multi_download_sweep() {
    // UP2 extension: TWO gated downloads — the legs interleave in
    // the visible order (add, ref, add, ref).
    let calls = RefCell::new(Vec::<&'static str>::new());
    updated(
        |_: u64| {},
        0,
        &[1, 2],
        |_: u64| true,
        |_: u64| false,
        |_: u64| calls.borrow_mut().push("add"),
        |_: u64| {
            calls.borrow_mut().push("ref");
            Ok(())
        },
        |_: String| {},
    );
    assert_eq!(calls.borrow().as_slice(), ["add", "ref", "add", "ref"]);
}

#[test]
fn unit_purity_x1000() {
    // UP8: the hook is PURE — 1000 identical runs.
    for _ in 0..1000 {
        let calls = RefCell::new(Vec::<&'static str>::new());
        updated(
            |_: u64| calls.borrow_mut().push("s"),
            1,
            &[2],
            |_: u64| true,
            |_: u64| false,
            |_: u64| calls.borrow_mut().push("a"),
            |_: u64| {
                calls.borrow_mut().push("r");
                Ok(())
            },
            |_: String| calls.borrow_mut().push("e"),
        );
        assert_eq!(calls.borrow().as_slice(), ["s", "a", "r"]);
    }
}
