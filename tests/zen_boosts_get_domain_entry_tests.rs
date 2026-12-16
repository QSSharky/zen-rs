// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getDomainEntry(domain)` —
// `src/zen/boosts/ZenBoostsManager.sys.mjs:132` (Q0532): absent →
// null (get NOT called); present → the stored entry as-is. Probe pins
// (/tmp/opencode/b103_probe.js P3; Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::get_domain_entry;
use std::cell::Cell;
use std::cell::RefCell;
use std::collections::HashMap;

/// The recording-seam harness: an entry map plus the has/get logs.
struct Registry {
    entries: RefCell<HashMap<String, String>>,
    has_calls: RefCell<Vec<String>>,
    get_calls: RefCell<Vec<String>>,
}

impl Registry {
    fn new() -> Self {
        Self {
            entries: RefCell::new(HashMap::new()),
            has_calls: RefCell::new(Vec::new()),
            get_calls: RefCell::new(Vec::new()),
        }
    }
    fn has(&self, domain: &str) -> bool {
        self.has_calls.borrow_mut().push(domain.to_string());
        self.entries.borrow().contains_key(domain)
    }
    fn get(&self, domain: &str) -> String {
        self.get_calls.borrow_mut().push(domain.to_string());
        self.entries
            .borrow()
            .get(domain)
            .cloned()
            .expect("entry present after the guard")
    }
}

#[test]
fn unit_present_returns_entry_identity() {
    // Probe P3a: present domain — Some(the stored entry), get fires
    // EXACTLY once with the exact domain.
    let reg = Registry::new();
    reg.entries
        .borrow_mut()
        .insert("a".to_string(), "entry-a".to_string());
    let got = get_domain_entry("a", |d| reg.has(d), |d| reg.get(d));
    assert_eq!(got, Some("entry-a".to_string()));
    assert_eq!(*reg.get_calls.borrow(), vec!["a".to_string()]);
}

#[test]
fn unit_absent_returns_none_without_get() {
    // Probe P3b: absent domain — None; get does NOT fire (the guard
    // short-circuits before the read).
    let reg = Registry::new();
    let got = get_domain_entry("zz", |d| reg.has(d), |d| reg.get(d));
    assert_eq!(got, None);
    assert!(reg.get_calls.borrow().is_empty());
    assert_eq!(*reg.has_calls.borrow(), vec!["zz".to_string()]);
}

#[test]
fn edge_empty_string_domain_like_any_key() {
    // The empty-string domain is an ordinary key — has("") decides;
    // no falsy special-casing inside the unit.
    let reg = Registry::new();
    reg.entries
        .borrow_mut()
        .insert(String::new(), "empty-entry".to_string());
    let present = get_domain_entry("", |d| reg.has(d), |d| reg.get(d));
    assert_eq!(present, Some("empty-entry".to_string()));
    // An EMPTY registry — has("") is false, so the guard short-circuits
    // and get does NOT fire: None (ordinary-key behaviour).
    let empty_reg = Registry::new();
    let truly_absent = get_domain_entry("", |d| empty_reg.has(d), |d| empty_reg.get(d));
    assert_eq!(truly_absent, None);
    assert!(empty_reg.get_calls.borrow().is_empty());
}

#[test]
fn unit_has_receives_exact_domain() {
    // The domain string passes through byte-for-byte (unicode, dots,
    // braces — no normalization).
    let weird = "домен.例{х}";
    let reg = Registry::new();
    let got = get_domain_entry(weird, |d| reg.has(d), |d| reg.get(d));
    assert_eq!(got, None);
    assert_eq!(*reg.has_calls.borrow(), vec![weird.to_string()]);
}

#[test]
fn family_pin_no_falsy_logic() {
    // Contrast with the falsy-guard siblings (load_boosts_from_store's
    // DOMAIN_EXPECTED_ERROR): get_domain_entry has NO falsy logic —
    // the has-gate alone decides (present → entry, absent → None).
    let reg = Registry::new();
    reg.entries
        .borrow_mut()
        .insert("a".to_string(), "e".to_string());
    assert_eq!(
        get_domain_entry("a", |d| reg.has(d), |d| reg.get(d)).is_some(),
        true
    );
    assert_eq!(
        get_domain_entry("b", |d| reg.has(d), |d| reg.get(d)).is_some(),
        false
    );
}

#[test]
fn purity_repeated_absent_always_none() {
    // Repeated absent calls: None every time (the unit is stateless;
    // the map is caller state).
    let reg = Registry::new();
    let gets = Cell::new(0usize);
    for _ in 0..5 {
        let got = get_domain_entry(
            "gone",
            |d| reg.has(d),
            |d| {
                gets.set(gets.get() + 1);
                reg.get(d)
            },
        );
        assert_eq!(got, None);
    }
    assert_eq!(gets.get(), 0);
}

#[test]
fn security_thousand_domains_mixed() {
    // 1000 mixed domains: present ones return their entries, absent
    // ones return None — the counters total exactly.
    let reg = Registry::new();
    for k in 0..500 {
        reg.entries
            .borrow_mut()
            .insert(format!("dom-{k}"), format!("e-{k}"));
    }
    let mut some_count = 0usize;
    for k in 0..1000 {
        let domain = format!("dom-{k}");
        let got = get_domain_entry(&domain, |d| reg.has(d), |d| reg.get(d));
        if k < 500 {
            assert_eq!(got, Some(format!("e-{k}")));
            some_count += 1;
        } else {
            assert_eq!(got, None);
        }
    }
    assert_eq!(some_count, 500);
}
