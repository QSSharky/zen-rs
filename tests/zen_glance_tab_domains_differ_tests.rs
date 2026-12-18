// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `tabDomainsDiffer(tab1, url2)` —
// `src/zen/glance/ZenGlanceManager.mjs:1716` (Q1280 — size 23 —
// PUBLIC): the !tab1 TRUTHINESS guard (→ true, 0 legs) + the
// «about:» startsWith prefix (→ true, 0 legs) + the
// isValidGlanceUrl DELEGATION guard (→ false, 1 leg) + the newURI
// host leg + the STRICT !== comparison — 0/1/2 legs. The try/catch
// → true mapping is host-wired (FINDINGS quirk). Citation:
// ZenGlanceManager.mjs:1716 — the queue row Q1280 (own line, exact,
// no range). Pins from probe b228_probe.js P3 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::tab_domains_differ;
use std::cell::RefCell;

fn run_tdd(
    order: &RefCell<Vec<String>>,
    tab1_present: bool,
    url1_spec: &str,
    url2_spec: &str,
    url2_host: &str,
    valid: bool,
    new_host: &str,
) -> bool {
    tab_domains_differ(
        tab1_present,
        url1_spec,
        url2_spec,
        url2_host,
        |spec| {
            order
                .borrow_mut()
                .push(format!("isValidGlanceUrl:{spec}:{valid}"));
            valid
        },
        |spec| {
            order.borrow_mut().push(format!("newURI:{spec}:{new_host}"));
            new_host.to_string()
        },
    )
}

#[test]
fn unit_reference_no_tab() {
    // P3: the !tab1 guard → true + ZERO legs (the probe P3 no-tab
    // witness — «differ» by default).
    let order = RefCell::new(Vec::new());
    let result = run_tdd(
        &order,
        false,
        "https://a.com",
        "https://b.com",
        "b.com",
        true,
        "a.com",
    );
    assert!(result);
    assert_eq!(order.borrow().len(), 0);
}

#[test]
fn about_prefix_guard() {
    // P3: the «about:» startsWith → true + ZERO legs (the VERBATIM
    // prefix — the pure in-port check; the probe P3 about witness).
    let order = RefCell::new(Vec::new());
    let result = run_tdd(
        &order,
        true,
        "about:blank",
        "https://b.com",
        "b.com",
        true,
        "a.com",
    );
    assert!(result);
    assert_eq!(order.borrow().len(), 0);
}

#[test]
fn invalid_glance_url_guard() {
    // P3: the invalid url2 → false + 1 leg (the isValidGlanceUrl
    // DELEGATION — the probe P3 invalid witness; the newURI leg is
    // NEVER reached).
    let order = RefCell::new(Vec::new());
    let result = run_tdd(
        &order,
        true,
        "https://a.com",
        "ftp://x",
        "x",
        false,
        "a.com",
    );
    assert!(!result);
    assert_eq!(*order.borrow(), vec!["isValidGlanceUrl:ftp://x:false"]);
}

#[test]
fn same_host_false() {
    // P3: the SAME host → false + 2 legs (the probe P3 same-host
    // witness).
    let order = RefCell::new(Vec::new());
    let result = run_tdd(
        &order,
        true,
        "https://a.com",
        "https://b.com",
        "b.com",
        true,
        "b.com",
    );
    assert!(!result);
    assert_eq!(order.borrow().len(), 2);
}

#[test]
fn different_host_true() {
    // P3: the DIFFERENT host → true + 2 legs (the probe P3 diff-host
    // witness — the STRICT !== comparison).
    let order = RefCell::new(Vec::new());
    let result = run_tdd(
        &order,
        true,
        "https://a.com",
        "https://b.com",
        "b.com",
        true,
        "a.com",
    );
    assert!(result);
    assert_eq!(
        *order.borrow(),
        vec![
            "isValidGlanceUrl:https://b.com:true",
            "newURI:https://a.com:a.com"
        ]
    );
}

#[test]
fn url1_flows_into_new_uri() {
    // P3: the url1_spec flows into the newURI seam (the a.com
    // witness — NOT the url2_spec; the JS newURI(url1) order).
    let order = RefCell::new(Vec::new());
    run_tdd(
        &order,
        true,
        "https://a.com",
        "https://b.com",
        "b.com",
        true,
        "z.com",
    );
    let legs = order.borrow();
    assert!(legs[1].starts_with("newURI:https://a.com:"));
}

#[test]
fn literal_leg_counts() {
    // The counts: the guard corners 0; the invalid 1; the full path
    // 2 (the four answer shapes).
    let no_tab = RefCell::new(Vec::new());
    run_tdd(
        &no_tab,
        false,
        "https://a.com",
        "https://b.com",
        "b.com",
        true,
        "a.com",
    );
    assert_eq!(no_tab.borrow().len(), 0);
    let about = RefCell::new(Vec::new());
    run_tdd(
        &about,
        true,
        "about:mozilla",
        "https://b.com",
        "b.com",
        true,
        "a.com",
    );
    assert_eq!(about.borrow().len(), 0);
    let invalid = RefCell::new(Vec::new());
    run_tdd(
        &invalid,
        true,
        "https://a.com",
        "chrome://x",
        "x",
        false,
        "a.com",
    );
    assert_eq!(invalid.borrow().len(), 1);
    let full = RefCell::new(Vec::new());
    run_tdd(
        &full,
        true,
        "https://a.com",
        "https://b.com",
        "b.com",
        true,
        "z.com",
    );
    assert_eq!(full.borrow().len(), 2);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the guards ALWAYS 0 legs; the full path
    // ALWAYS 2 legs; the answers stable (no drift).
    for i in 0..1000u64 {
        let no_tab = RefCell::new(Vec::new());
        let r0 = run_tdd(
            &no_tab,
            false,
            "https://a.com",
            "https://b.com",
            "b.com",
            true,
            "z.com",
        );
        assert!(r0, "iteration {i}");
        assert_eq!(no_tab.borrow().len(), 0, "iteration {i}");
        let full = RefCell::new(Vec::new());
        let r1 = run_tdd(
            &full,
            true,
            "https://a.com",
            "https://b.com",
            "b.com",
            true,
            "z.com",
        );
        assert!(r1, "iteration {i}");
        assert_eq!(full.borrow().len(), 2, "iteration {i}");
        let same = RefCell::new(Vec::new());
        let r2 = run_tdd(
            &same,
            true,
            "https://a.com",
            "https://b.com",
            "b.com",
            true,
            "b.com",
        );
        assert!(!r2, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // Long specs (1000+ chars) — the legs carry them verbatim; the
    // startsWith prefix stays exact (a long «about:»-prefixed URL).
    let long_url = format!("about:{}", "x".repeat(1000));
    let order = RefCell::new(Vec::new());
    let result = run_tdd(
        &order,
        true,
        &long_url,
        "https://b.com",
        "b.com",
        true,
        "z.com",
    );
    assert!(result);
    assert_eq!(order.borrow().len(), 0);
    // Empty hosts — the STRICT comparison still exact: the newURI
    // host «» EQUALS url2_host «» → same → false (differ NOT).
    let empty = RefCell::new(Vec::new());
    let result2 = run_tdd(&empty, true, "https://a.com", "https://b.com", "", true, "");
    assert!(!result2);
}
