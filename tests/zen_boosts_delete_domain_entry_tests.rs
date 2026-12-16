// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `deleteDomainEntry(domain)` —
// `src/zen/boosts/ZenBoostsManager.sys.mjs:144` (Q0533): deletes the
// domain from registeredDomains ONLY when `has(domain)` fires (the
// guard is redundant in JS Map semantics — mirrored, not simplified).
// Probe pins (/tmp/opencode/b101_probe.js P4/P5/P5b; Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::delete_domain_entry;
use std::cell::Cell;
use std::cell::RefCell;
use std::collections::HashSet;

/// The recording-seam harness: a set of present domains plus the
/// has/delete call logs (the P4/P5 witness). The set uses RefCell
/// interior mutability so the has/delete seams can observe AND mutate
/// it through `&self`.
struct Registry {
    present: RefCell<HashSet<String>>,
    has_calls: RefCell<Vec<String>>,
    del_calls: RefCell<Vec<String>>,
}

impl Registry {
    fn new(present: &[&str]) -> Self {
        Self {
            present: RefCell::new(present.iter().map(|s| s.to_string()).collect()),
            has_calls: RefCell::new(Vec::new()),
            del_calls: RefCell::new(Vec::new()),
        }
    }
    fn has(&self, domain: &str) -> bool {
        self.has_calls.borrow_mut().push(domain.to_string());
        self.present.borrow().contains(domain)
    }
    fn del(&self, domain: &str) {
        self.del_calls.borrow_mut().push(domain.to_string());
        self.present.borrow_mut().remove(domain);
    }
}

#[test]
fn unit_present_domain_deleted() {
    // Probe P4: present domain — has fires once, delete fires once
    // with the exact domain, the domain is removed.
    let reg = Registry::new(&["a", "b"]);
    delete_domain_entry("a", |d| reg.has(d), |d| reg.del(d));
    assert_eq!(*reg.has_calls.borrow(), vec!["a".to_string()]);
    assert_eq!(*reg.del_calls.borrow(), vec!["a".to_string()]);
    assert!(!reg.present.borrow().contains("a"));
    assert!(reg.present.borrow().contains("b"));
}

#[test]
fn unit_absent_domain_guarded() {
    // Probe P5: absent domain — has fires, delete does NOT fire (the
    // guard witness: the redundant `has` check is mirrored).
    let reg = Registry::new(&["b"]);
    delete_domain_entry("zz", |d| reg.has(d), |d| reg.del(d));
    assert_eq!(*reg.has_calls.borrow(), vec!["zz".to_string()]);
    assert!(reg.del_calls.borrow().is_empty());
}

#[test]
fn unit_delete_receives_exact_domain() {
    // The domain string passes through byte-for-byte (unicode, dots,
    // braces — no normalization anywhere in the unit).
    let weird = "домен.例{х}";
    let reg = Registry::new(&[weird]);
    delete_domain_entry(weird, |d| reg.has(d), |d| reg.del(d));
    assert_eq!(*reg.del_calls.borrow(), vec![weird.to_string()]);
}

#[test]
fn edge_empty_string_domain_like_any_key() {
    // Probe P5b: the empty-string domain behaves like any other key —
    // no falsy special-casing inside delete_domain_entry (present →
    // delete; absent → guard).
    let reg = Registry::new(&[""]);
    delete_domain_entry("", |d| reg.has(d), |d| reg.del(d));
    assert_eq!(*reg.del_calls.borrow(), vec![String::new()]);
    let reg2 = Registry::new(&["x"]);
    delete_domain_entry("", |d| reg2.has(d), |d| reg2.del(d));
    assert!(reg2.del_calls.borrow().is_empty());
}

#[test]
fn family_pin_guard_vs_falsy_sibling() {
    // Contrast with the falsy-guard sibling `load_boosts_from_store`
    // (DOMAIN_EXPECTED_ERROR fires for null AND ""): delete_domain_
    // entry has NO falsy logic — the empty string is an ordinary key
    // (the has-gate decides).
    let reg = Registry::new(&[""]);
    delete_domain_entry("", |d| reg.has(d), |d| reg.del(d));
    assert_eq!(reg.has_calls.borrow().len(), 1);
    assert_eq!(reg.del_calls.borrow().len(), 1);
}

#[test]
fn purity_repeated_absent_zero_deletes() {
    // Repeated calls for an absent domain: has every time, delete
    // never (the guard is deterministic).
    let reg = Registry::new(&[]);
    let absent_deletes = Cell::new(0usize);
    for _ in 0..5 {
        delete_domain_entry(
            "gone",
            |d| reg.has(d),
            |d| {
                absent_deletes.set(absent_deletes.get() + 1);
                reg.del(d);
            },
        );
    }
    assert_eq!(reg.has_calls.borrow().len(), 5);
    assert_eq!(absent_deletes.get(), 0);
}

#[test]
fn security_thousand_domains_mixed() {
    // 1000 mixed domains: present ones deleted, absent ones guarded —
    // the counters total exactly.
    let present: Vec<String> = (0..500).map(|k| format!("dom-{k}")).collect();
    let reg = Registry::new(&present.iter().map(|s| s.as_str()).collect::<Vec<_>>());
    let deletes = Cell::new(0usize);
    for k in 0..1000 {
        let domain = format!("dom-{k}");
        delete_domain_entry(
            &domain,
            |d| reg.has(d),
            |d| {
                deletes.set(deletes.get() + 1);
                reg.del(d);
            },
        );
    }
    assert_eq!(deletes.get(), 500);
    assert_eq!(reg.has_calls.borrow().len(), 1000);
}
