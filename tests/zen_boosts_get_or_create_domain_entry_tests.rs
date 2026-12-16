// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getOrCreateDomainEntry(domain)` —
// `src/zen/boosts/ZenBoostsManager.sys.mjs:119` (Q0531): absent →
// create + set, then get; present → the existing entry as-is. Probe
// pins (/tmp/opencode/b103_probe.js P1a/P2/P8a; Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::{create_domain_entry, get_or_create_domain_entry};
use std::cell::Cell;
use std::cell::RefCell;
use std::collections::HashMap;

/// The recording-seam harness: an entry map plus the has/create/set/get
/// call logs (the P1a/P2 witness).
struct Registry<E> {
    entries: RefCell<HashMap<String, E>>,
    has_calls: RefCell<Vec<String>>,
    create_calls: Cell<usize>,
    set_calls: RefCell<Vec<String>>,
    get_calls: RefCell<Vec<String>>,
}

impl<E: Clone> Registry<E> {
    fn new() -> Self {
        Self {
            entries: RefCell::new(HashMap::new()),
            has_calls: RefCell::new(Vec::new()),
            create_calls: Cell::new(0),
            set_calls: RefCell::new(Vec::new()),
            get_calls: RefCell::new(Vec::new()),
        }
    }
    fn has(&self, domain: &str) -> bool {
        self.has_calls.borrow_mut().push(domain.to_string());
        self.entries.borrow().contains_key(domain)
    }
    fn set(&self, domain: &str, value: E) {
        self.set_calls.borrow_mut().push(domain.to_string());
        self.entries.borrow_mut().insert(domain.to_string(), value);
    }
    fn get(&self, domain: &str) -> E {
        self.get_calls.borrow_mut().push(domain.to_string());
        self.entries
            .borrow()
            .get(domain)
            .cloned()
            .expect("entry present after the guard")
    }
}

#[test]
fn unit_absent_creates_and_sets() {
    // Probe P1a: absent domain — create fires once, set fires with the
    // created value, get returns the fresh entry.
    let reg = Registry::<String>::new();
    let got = get_or_create_domain_entry(
        "a",
        |d| reg.has(d),
        || {
            reg.create_calls.set(reg.create_calls.get() + 1);
            "fresh".to_string()
        },
        |d, v| reg.set(d, v),
        |d| reg.get(d),
    );
    assert_eq!(reg.create_calls.get(), 1);
    assert_eq!(*reg.set_calls.borrow(), vec!["a".to_string()]);
    assert_eq!(got, "fresh");
    assert_eq!(*reg.get_calls.borrow(), vec!["a".to_string()]);
}

#[test]
fn unit_present_returns_existing_verbatim() {
    // Probe P2: present domain — create does NOT fire, set does NOT
    // fire, the EXISTING entry is returned (identity — no recreation).
    let reg = Registry::<String>::new();
    reg.entries
        .borrow_mut()
        .insert("b".to_string(), "existing".to_string());
    let got = get_or_create_domain_entry(
        "b",
        |d| reg.has(d),
        || {
            reg.create_calls.set(reg.create_calls.get() + 1);
            "fresh".to_string()
        },
        |d, v| reg.set(d, v),
        |d| reg.get(d),
    );
    assert_eq!(reg.create_calls.get(), 0);
    assert!(reg.set_calls.borrow().is_empty());
    assert_eq!(got, "existing");
}

#[test]
fn unit_get_fires_exactly_once() {
    // Probe P1a/P2b: get_domain fires EXACTLY once per call — in both
    // branches (absent: after the set; present: directly).
    let reg = Registry::<String>::new();
    let absent = get_or_create_domain_entry(
        "x",
        |d| reg.has(d),
        || "fresh".to_string(),
        |d, v| reg.set(d, v),
        |d| reg.get(d),
    );
    assert_eq!(reg.get_calls.borrow().len(), 1);
    reg.entries
        .borrow_mut()
        .insert("y".to_string(), "old".to_string());
    let present = get_or_create_domain_entry(
        "y",
        |d| reg.has(d),
        || "fresh".to_string(),
        |d, v| reg.set(d, v),
        |d| reg.get(d),
    );
    assert_eq!(reg.get_calls.borrow().len(), 2);
    assert_eq!((absent, present), ("fresh".to_string(), "old".to_string()));
}

#[test]
fn edge_set_value_is_the_created_one() {
    // Probe P1a/P2: the value stored via set is the EXACT value the
    // create seam produced (identity — the String stand-in flows
    // byte-for-byte).
    let reg = Registry::<String>::new();
    get_or_create_domain_entry(
        "k",
        |d| reg.has(d),
        || "created-value".to_string(),
        |d, v| reg.set(d, v),
        |d| reg.get(d),
    );
    assert_eq!(
        reg.entries.borrow().get("k"),
        Some(&"created-value".to_string())
    );
}

#[test]
fn family_pin_natural_wiring_factory() {
    // The natural wiring of the create_entry seam: the Q0530 factory
    // `create_domain_entry` (E = NewDomainEntry) — the created entry
    // carries the observed initial values (empty boost map + null).
    let entries: RefCell<HashMap<String, rewritten_rust::zen::boosts::NewDomainEntry>> =
        RefCell::new(HashMap::new());
    let got = get_or_create_domain_entry(
        "dom",
        |d| entries.borrow().contains_key(d),
        create_domain_entry,
        |d, v| {
            entries.borrow_mut().insert(d.to_string(), v);
        },
        |d| entries.borrow().get(d).cloned().expect("present"),
    );
    assert!(got.boost_entries.is_empty());
    assert!(got.active_boost_id.is_none());
}

#[test]
fn purity_repeated_absent_calls_fresh_each_time() {
    // Probe P8a: the unit caches NOTHING — a repeated absent call
    // (with a fresh map each run) creates again; the same-run present
    // lookup returns the stored value (identity).
    for _ in 0..3 {
        let entries: RefCell<HashMap<String, usize>> = RefCell::new(HashMap::new());
        let creates = Cell::new(0usize);
        let first = get_or_create_domain_entry(
            "x",
            |d| entries.borrow().contains_key(d),
            || {
                creates.set(creates.get() + 1);
                creates.get()
            },
            |d, v| {
                entries.borrow_mut().insert(d.to_string(), v);
            },
            |d| *entries.borrow().get(d).expect("present"),
        );
        let second = get_or_create_domain_entry(
            "x",
            |d| entries.borrow().contains_key(d),
            || {
                creates.set(creates.get() + 1);
                creates.get()
            },
            |d, v| {
                entries.borrow_mut().insert(d.to_string(), v);
            },
            |d| *entries.borrow().get(d).expect("present"),
        );
        assert_eq!(creates.get(), 1);
        assert_eq!(first, second);
    }
}

#[test]
fn security_thousand_absent_domains() {
    // 1000 absent domains — each creates exactly once (the counters
    // total; no crash).
    let entries: RefCell<HashMap<String, usize>> = RefCell::new(HashMap::new());
    let creates = Cell::new(0usize);
    for k in 0..1000usize {
        let domain = format!("dom-{k}");
        get_or_create_domain_entry(
            &domain,
            |d| entries.borrow().contains_key(d),
            || {
                creates.set(creates.get() + 1);
                creates.get()
            },
            |d, v| {
                entries.borrow_mut().insert(d.to_string(), v);
            },
            |d| *entries.borrow().get(d).expect("present"),
        );
    }
    assert_eq!(creates.get(), 1000);
    assert_eq!(entries.borrow().len(), 1000);
}
