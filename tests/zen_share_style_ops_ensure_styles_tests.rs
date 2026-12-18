// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#ensureStyles()` —
// `src/zen/share/ZenShareManager.mjs:342` (Q2320 — size 10 —
// PRIVATE): the stylesLoaded guard + the VERBATIM sheet URI leg
// (the AUTHOR_SHEET second arg — ambient → host-wired; the
// state flip host-side). Citation: ZenShareManager.mjs:342 —
// the queue row Q2320 (own line, exact, no range). Pins from
// probe b235_probe.js P3 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::share::ensure_styles;
use std::cell::RefCell;

fn run_es(order: &RefCell<Vec<String>>, styles_loaded: bool) {
    ensure_styles(styles_loaded, |uri| {
        order.borrow_mut().push(format!("loadSheet:{uri}"));
    });
}

fn reference_es(order: &RefCell<Vec<String>>, styles_loaded: bool) {
    // Independent test reference for the original body
    // (ZenShareManager.mjs:342-351): the guard + the URI leg.
    if styles_loaded {
        return;
    }
    order
        .borrow_mut()
        .push("loadSheet:chrome://browser/content/zen-styles/zen-share.css".to_string());
}

#[test]
fn unit_reference_matrix() {
    // The port legs equal the independent reference (both arms).
    let port = RefCell::new(Vec::new());
    let reference = RefCell::new(Vec::new());
    run_es(&port, false);
    reference_es(&reference, false);
    assert_eq!(*port.borrow(), *reference.borrow());
    run_es(&port, true);
    reference_es(&reference, true);
    assert_eq!(*port.borrow(), *reference.borrow());
}

#[test]
fn guard_arm() {
    // The GUARD arm (styles_loaded=true) — 0 legs: the sheet
    // NEVER loads twice (the probe P3 on witness).
    let order = RefCell::new(Vec::new());
    run_es(&order, true);
    assert_eq!(order.borrow().len(), 0);
}

#[test]
fn load_arm() {
    // The LOAD arm (styles_loaded=false) — 1 leg (the probe P3
    // off witness).
    let order = RefCell::new(Vec::new());
    run_es(&order, false);
    assert_eq!(order.borrow().len(), 1);
}

#[test]
fn verbatim_uri_pin() {
    // The VERBATIM sheet URI rides the port side EXACTLY
    // (chrome:// scheme + zen-styles path + zen-share.css).
    let order = RefCell::new(Vec::new());
    run_es(&order, false);
    assert_eq!(
        order.borrow()[0],
        "loadSheet:chrome://browser/content/zen-styles/zen-share.css"
    );
    let legs = order.borrow();
    let uri = legs[0].trim_start_matches("loadSheet:");
    assert!(uri.starts_with("chrome://browser/content/zen-styles/"));
    assert!(uri.ends_with("zen-share.css"));
}

#[test]
fn literal_leg_counts() {
    // The counts: the guard 0; the load 1 (the two answer
    // shapes of this port).
    let guard = RefCell::new(Vec::new());
    run_es(&guard, true);
    assert_eq!(guard.borrow().len(), 0);
    let load = RefCell::new(Vec::new());
    run_es(&load, false);
    assert_eq!(load.borrow().len(), 1);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the arms stable (no drift).
    for i in 0..1000u64 {
        let guard = RefCell::new(Vec::new());
        run_es(&guard, i % 2 == 0);
        assert_eq!(
            guard.borrow().len(),
            if i % 2 == 0 { 0 } else { 1 },
            "iteration {i}"
        );
    }
}

#[test]
fn security_extremes() {
    // The port carries no handles — the security pin: the seam
    // fires AT MOST once per call (no double-load path) and
    // the URI is a compile-time constant (no injection
    // surface).
    let order = RefCell::new(Vec::new());
    run_es(&order, false);
    run_es(&order, false);
    // Each call loads once — the port itself has no state;
    // the state flip is the caller's duty (host-side).
    assert_eq!(order.borrow().len(), 2);
    assert_eq!(order.borrow()[0], order.borrow()[1]);
}
