// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `isValidSharedDomain(domain)` —
// `src/zen/boosts/ZenBoostsManager.sys.mjs:816` (queue row Q0563 — own
// line, exact, no range; size 10): the typeof guard + the verbatim
// regex `/^[a-z0-9.-]{1,253}$/i` + the URL host comparison (the early
// `url` port composition; the seam None = the throw → catch leg).
// Pins from probe b247_probe.js V1–V14 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::is_valid_shared_domain;
use std::cell::RefCell;

#[derive(Default)]
struct UrlLog {
    urls: RefCell<Vec<String>>,
}

/// The url_host seam: records the BUILT URL string (the template
/// literal «https://{domain}/» — port-side verbatim, probe V14) and
/// answers from the modelled host (None = the WHATWG constructor
/// threw → the catch leg).
fn url_seam<'a>(
    log: &'a UrlLog,
    host: Option<&'a str>,
) -> impl FnOnce(&str) -> Option<String> + 'a {
    move |url: &str| {
        log.urls.borrow_mut().push(url.to_string());
        host.map(str::to_string)
    }
}

#[test]
fn unit_none_false_url_seam_never_fires() {
    // Probe V1: undefined (the seam None) → the typeof guard fails →
    // false; the || SHORT-CIRCUIT — the regex AND the URL leg NEVER
    // run.
    let log = UrlLog::default();
    let r = is_valid_shared_domain(None, url_seam(&log, Some("example.com")));
    assert!(!r);
    assert!(log.urls.borrow().is_empty());
}

#[test]
fn unit_empty_string_false_quantifier() {
    // Probe V4: «» — the {1,253} quantifier requires ≥1 character →
    // false; the URL leg never runs.
    let log = UrlLog::default();
    let r = is_valid_shared_domain(Some(""), url_seam(&log, Some("")));
    assert!(!r);
    assert!(log.urls.borrow().is_empty());
}

#[test]
fn unit_two_fifty_four_chars_false() {
    // Probe V6: 254 characters → the {1,253} quantifier fails → false.
    let log = UrlLog::default();
    let long = "x".repeat(254);
    let r = is_valid_shared_domain(Some(&long), url_seam(&log, Some(&long)));
    assert!(!r);
    assert!(log.urls.borrow().is_empty());
}

#[test]
fn unit_two_fifty_three_chars_passes_regex() {
    // Probe V5: 253 characters → the regex passes → the URL leg runs
    // → the host matches → true.
    let log = UrlLog::default();
    let long = "x".repeat(253);
    let r = is_valid_shared_domain(Some(&long), url_seam(&log, Some(&long)));
    assert!(r);
    assert_eq!(log.urls.borrow().len(), 1);
}

#[test]
fn unit_valid_domain_true_and_url_built_verbatim() {
    // Probe V7 + V14: «example.com» → the seam receives the BUILT URL
    // «https://example.com/» (the template literal port-side verbatim);
    // the host comparison matches → true.
    let log = UrlLog::default();
    let r = is_valid_shared_domain(Some("example.com"), url_seam(&log, Some("example.com")));
    assert!(r);
    assert_eq!(*log.urls.borrow(), vec!["https://example.com/".to_string()]);
}

#[test]
fn unit_url_throw_false_catch_leg() {
    // Probe V10 mirror: the seam None = the WHATWG constructor threw
    // («999.999.999.999» empirically throws) → the catch leg → false.
    let log = UrlLog::default();
    let r = is_valid_shared_domain(Some("999.999.999.999"), url_seam(&log, None));
    assert!(!r);
    assert_eq!(
        *log.urls.borrow(),
        vec!["https://999.999.999.999/".to_string()]
    );
}

#[test]
fn unit_host_mismatch_false_ipv4_shorthand() {
    // Probe V9 mirror: «0» passes the regex, but the WHATWG IPv4
    // shorthand host «0.0.0.0» ≠ «0» → false (the mismatch route).
    let log = UrlLog::default();
    let r = is_valid_shared_domain(Some("0"), url_seam(&log, Some("0.0.0.0")));
    assert!(!r);
    assert_eq!(*log.urls.borrow(), vec!["https://0/".to_string()]);
}

#[test]
fn unit_uppercase_domain_lowercase_comparison() {
    // Probe V8: «EXAMPLE.COM» passes the regex (the i flag); the URL
    // parser lowercases the host — the port compares against
    // to_lowercase («example.com») → true.
    let log = UrlLog::default();
    let r = is_valid_shared_domain(Some("EXAMPLE.COM"), url_seam(&log, Some("example.com")));
    assert!(r);
    assert_eq!(*log.urls.borrow(), vec!["https://EXAMPLE.COM/".to_string()]);
}

#[test]
fn unit_dot_labels_pass_regex_and_match() {
    // Probe V12 mirror: the dot-labels «.com»/«com.»/«a..b» pass the
    // regex class; the modelled host matches the lowercased domain →
    // true for all three.
    for domain in [".com", "com.", "a..b"] {
        let log = UrlLog::default();
        let r = is_valid_shared_domain(Some(domain), url_seam(&log, Some(domain)));
        assert!(r, "domain {domain:?} must pass");
        assert_eq!(*log.urls.borrow(), vec![format!("https://{domain}/")]);
    }
}

#[test]
fn unit_invalid_class_characters_false() {
    // Probe V13: «exämple» (non-ASCII), «a_b» (underscore), «a b»
    // (space), «a@b» (at) — the [a-z0-9.-] class rejects → false; the
    // URL leg never runs.
    for domain in ["exämple", "a_b", "a b", "a@b", "a#b", "a/b"] {
        let log = UrlLog::default();
        let r = is_valid_shared_domain(Some(domain), url_seam(&log, Some(domain)));
        assert!(!r, "domain {domain:?} must fail the class");
        assert!(log.urls.borrow().is_empty());
    }
}
