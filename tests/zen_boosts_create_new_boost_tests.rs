// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `createNewBoost(domain)` —
// `src/zen/boosts/ZenBoostsManager.sys.mjs:240` (Q0537): the
// falsy-domain guard (error + RETURN null — diverges from the
// load sibling's continue), then uuid → factory → getOrCreate →
// set → record. Probe pins (/tmp/opencode/b104_probe.js P3/P4/P5/P7;
// Node v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::manager_ops::DOMAIN_EXPECTED_ERROR;
use rewritten_rust::zen::boosts::{create_new_boost, get_empty_boost_entry, EmptyBoostEntry};
use std::cell::Cell;
use std::cell::RefCell;
use std::collections::HashMap;

/// The recording harness: the registeredDomains stand-in (domain →
/// id → entry), the seam-call order, the console errors and the
/// uuid counter (the P3/P4 witness).
#[derive(Default)]
struct Harness {
    registry: RefCell<HashMap<String, HashMap<String, EmptyBoostEntry>>>,
    order: RefCell<Vec<String>>,
    errors: RefCell<Vec<String>>,
    uuid: Cell<usize>,
}

impl Harness {
    fn run(&self, domain: Option<&str>) -> Option<rewritten_rust::zen::boosts::CreatedBoost> {
        create_new_boost(
            domain,
            |msg| self.errors.borrow_mut().push(msg.to_string()),
            || {
                self.order.borrow_mut().push("uuid".to_string());
                self.uuid.set(self.uuid.get() + 1);
                format!("uuid-{}", self.uuid.get())
            },
            |d| self.get_or_create(d),
            |d, id, entry| self.set_entry(d, id, entry),
        )
    }
    fn get_or_create(&self, domain: Option<&str>) {
        self.order.borrow_mut().push("getOrCreate".to_string());
        if let Some(d) = domain {
            self.registry.borrow_mut().entry(d.to_string()).or_default();
        }
    }
    fn set_entry(&self, domain: Option<&str>, id: String, entry: EmptyBoostEntry) {
        self.order.borrow_mut().push("set".to_string());
        if let Some(d) = domain {
            self.registry
                .borrow_mut()
                .entry(d.to_string())
                .or_default()
                .insert(id, entry);
        }
    }
}

#[test]
fn unit_happy_order_and_record() {
    // Probe P4: the order uuid → getOrCreate → set (the factory call
    // is DIRECT-WIRED — structural witness: the returned entry equals
    // a fresh factory output); the record carries the uuid id, the
    // verbatim domain and the fresh entry.
    let h = Harness::default();
    let boost = h.run(Some("example.com")).expect("created");
    assert_eq!(
        *h.order.borrow(),
        vec![
            "uuid".to_string(),
            "getOrCreate".to_string(),
            "set".to_string()
        ]
    );
    assert_eq!(boost.id, "uuid-1");
    assert_eq!(boost.domain.as_deref(), Some("example.com"));
    assert_eq!(boost.boost_entry, get_empty_boost_entry());
    assert!(h.errors.borrow().is_empty());
}

#[test]
fn unit_falsy_null_guard_returns_none() {
    // Probe P3 (null): one console error with the EXACT shared
    // literal, None result, uuid NOT called, nothing registered.
    let h = Harness::default();
    let got = h.run(None);
    assert!(got.is_none());
    assert_eq!(*h.errors.borrow(), vec![DOMAIN_EXPECTED_ERROR.to_string()]);
    assert_eq!(h.uuid.get(), 0);
    assert!(h.registry.borrow().is_empty());
}

#[test]
fn edge_falsy_empty_string_guard() {
    // Probe P3 (""): the empty string is falsy in JS — the SAME
    // guard fires (the load_boosts_from_store falsy precedent:
    // null AND "").
    let h = Harness::default();
    let got = h.run(Some(""));
    assert!(got.is_none());
    assert_eq!(*h.errors.borrow(), vec![DOMAIN_EXPECTED_ERROR.to_string()]);
    assert_eq!(h.uuid.get(), 0);
}

#[test]
fn unit_stored_entry_is_the_factory_output() {
    // Probe P4: the set seam stores the EXACT factory output (the
    // registry entry compares equal to a fresh empty entry; the
    // identity flows through the value seam).
    let h = Harness::default();
    let boost = h.run(Some("d")).expect("created");
    let stored = h
        .registry
        .borrow()
        .get("d")
        .expect("domain registered")
        .get(&boost.id)
        .cloned()
        .expect("entry stored");
    assert_eq!(stored, boost.boost_entry);
    assert_eq!(stored, get_empty_boost_entry());
}

#[test]
fn edge_domain_verbatim_passthrough() {
    // Probe P5: the domain passes through VERBATIM (unicode, dots,
    // braces — no normalization) into BOTH the registry key and the
    // record.
    let h = Harness::default();
    let weird = "домен.{х}";
    let boost = h.run(Some(weird)).expect("created");
    assert_eq!(boost.domain.as_deref(), Some(weird));
    assert!(h.registry.borrow().contains_key(weird));
}

#[test]
fn family_pin_guard_divergence_and_shared_literal() {
    // The guard DIVERGES from the load sibling (load_boosts_from_store
    // CONTINUES after the error; createNewBoost RETURNS null —
    // recorded in both docs, not unified) and REUSES the same
    // console literal (the DOMAIN_EXPECTED_ERROR const doc pins the
    // :242 reuse).
    let h = Harness::default();
    assert!(h.run(None).is_none());
    let errs = h.errors.borrow();
    assert_eq!(errs.len(), 1);
    assert!(errs[0].starts_with("[ZenBoostsManager]"));
    assert!(errs[0].ends_with("got null."));
}

#[test]
fn purity_repeated_calls_unique_ids() {
    // The uuid seam fires once per call — repeated calls get UNIQUE
    // ids (the seam owns the id generation; the unit is stateless).
    let h = Harness::default();
    let mut ids = Vec::new();
    for _ in 0..3 {
        let boost = h.run(Some("d")).expect("created");
        ids.push(boost.id);
    }
    assert_eq!(
        ids,
        vec![
            "uuid-1".to_string(),
            "uuid-2".to_string(),
            "uuid-3".to_string()
        ]
    );
}

#[test]
fn security_thousand_calls_total() {
    // Probe P7: 1000 calls — unique ids, the set fires every call,
    // the registry holds every entry (the counter witness).
    let h = Harness::default();
    let mut ids = std::collections::HashSet::new();
    for _ in 0..1000 {
        let boost = h.run(Some("dom")).expect("created");
        ids.insert(boost.id);
    }
    assert_eq!(ids.len(), 1000);
    assert_eq!(h.uuid.get(), 1000);
    assert_eq!(h.registry.borrow().get("dom").expect("domain").len(), 1000);
}
