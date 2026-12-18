// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `canBoostSite(uri)` —
// `src/zen/boosts/ZenBoostsManager.sys.mjs:681` (queue row Q0560 — own
// line, exact, no range; size 6): the two-leg guard `!uri ||
// !uri.schemeIs` + the `||` short-circuit over the two scheme checks.
// Pins from probe b245_probe.js C1–C6 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::can_boost_site;
use std::cell::RefCell;

/// Scheme-map seam: records every scheme argument in call order and
/// answers from the map (missing key → false, the JS `undefined` →
/// falsy behaviour).
fn scheme_seam(
    calls: &RefCell<Vec<String>>,
    http: bool,
    https: bool,
) -> impl FnMut(&str) -> bool + '_ {
    move |scheme: &str| {
        calls.borrow_mut().push(scheme.to_string());
        match scheme {
            "http" => http,
            "https" => https,
            _ => false,
        }
    }
}

/// Independent test reference for the original body
/// (ZenBoostsManager.sys.mjs:681-686): the guard + the short-circuit.
fn reference_can_boost_site(uri_present: bool, scheme_is: Option<&dyn Fn(&str) -> bool>) -> bool {
    if !uri_present {
        return false;
    }
    match scheme_is {
        None => false,
        Some(f) => f("http") || f("https"),
    }
}

#[test]
fn unit_uri_absent_false() {
    // Probe C1: `!uri` leg — false BEFORE any scheme call (the null uri
    // never touches `.schemeIs`).
    let calls = RefCell::new(Vec::new());
    let mut seam = scheme_seam(&calls, true, true);
    let r = can_boost_site(false, Some(&mut seam));
    assert!(!r);
    assert!(calls.borrow().is_empty());
}

#[test]
fn unit_leg_independence() {
    // The `!uri` leg PRECEDES the method leg: uri absent + an always-true
    // seam still yields false with zero calls.
    let calls = RefCell::new(Vec::new());
    let mut seam = scheme_seam(&calls, true, true);
    let r = can_boost_site(false, Some(&mut seam));
    assert!(!r);
    assert!(calls.borrow().is_empty());
}

#[test]
fn unit_method_absent_false() {
    // Probe C2: `!uri.schemeIs` leg — the uri present but the method
    // missing → false (the seam is None; the fn-pointer type annotation
    // anchors the generic).
    let r = can_boost_site(true, None::<fn(&str) -> bool>);
    assert!(!r);
}

#[test]
fn unit_http_true_short_circuits() {
    // Probe C3: http true → the result is true and `https` is NEVER
    // called (the `||` short-circuit).
    let calls = RefCell::new(Vec::new());
    let mut seam = scheme_seam(&calls, true, false);
    let r = can_boost_site(true, Some(&mut seam));
    assert!(r);
    assert_eq!(*calls.borrow(), vec!["http".to_string()]);
}

#[test]
fn unit_https_fallback_order() {
    // Probe C4: http false + https true → true; BOTH schemes called, in
    // the source order http THEN https.
    let calls = RefCell::new(Vec::new());
    let mut seam = scheme_seam(&calls, false, true);
    let r = can_boost_site(true, Some(&mut seam));
    assert!(r);
    assert_eq!(
        *calls.borrow(),
        vec!["http".to_string(), "https".to_string()]
    );
}

#[test]
fn unit_both_false() {
    // Probe C5: both schemes false → false; both called (no early exit).
    let calls = RefCell::new(Vec::new());
    let mut seam = scheme_seam(&calls, false, false);
    let r = can_boost_site(true, Some(&mut seam));
    assert!(!r);
    assert_eq!(calls.borrow().len(), 2);
}

#[test]
fn unit_scheme_literals_verbatim() {
    // Probe C6 (literals): the scheme arguments are the port-owned
    // VERBATIM «http»/«https» — an unknown scheme (the seam's `_ =>`
    // arm) is never requested by the port.
    let calls = RefCell::new(Vec::new());
    let mut seam = scheme_seam(&calls, false, false);
    let _r = can_boost_site(true, Some(&mut seam));
    for scheme in calls.borrow().iter() {
        assert!(
            scheme == "http" || scheme == "https",
            "unexpected scheme {scheme}"
        );
    }
}

#[test]
fn unit_reference_matrix() {
    // The port legs equal the independent reference over the guard ×
    // scheme matrix (4 combinations + the two guard-only cases).
    for uri_present in [false, true] {
        for (http, https) in [(false, false), (true, false), (false, true), (true, true)] {
            let calls = RefCell::new(Vec::new());
            let mut seam = scheme_seam(&calls, http, https);
            let port_r = can_boost_site(uri_present, Some(&mut seam));
            let ref_r = reference_can_boost_site(
                uri_present,
                Some(&|s: &str| match s {
                    "http" => http,
                    "https" => https,
                    _ => false,
                }),
            );
            assert_eq!(
                port_r, ref_r,
                "uri_present={uri_present} http={http} https={https}"
            );
        }
    }
    // The guard-only case: method absent → false on both sides.
    assert!(!reference_can_boost_site(true, None));
}
