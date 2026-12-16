// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `loadActiveBoostFromStore(domain)` —
// `src/zen/boosts/ZenBoostsManager.sys.mjs:312` (Q0541): absent →
// null; empty map → createNewBoost AS-IS; has(activeBoostId) → the
// record with the STORED entry; the falsy-domain guard CONTINUES.
// Probe pins (/tmp/opencode/b105_probe.js P7-P13; Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::manager_ops::DOMAIN_EXPECTED_ERROR;
use rewritten_rust::zen::boosts::{
    create_new_boost, get_empty_boost_entry, BoostEntry, CreatedBoost, LoadActiveDomainEntry,
    LoadedActiveBoost,
};
use std::cell::Cell;
use std::cell::RefCell;

/// The recording harness: the configured domain-entry view (what
/// get_domain_entry returns), the raw-domain log, the console errors,
/// the uuid counter and the create-call counter. The stored values
/// are the OPAQUE BoostEntry markers (ZST — structural witness).
#[derive(Default)]
struct Harness {
    view: RefCell<Option<LoadActiveDomainEntry>>,
    view_calls: RefCell<Vec<String>>,
    errors: RefCell<Vec<String>>,
    uuid: Cell<usize>,
    create_calls: Cell<usize>,
}

impl Harness {
    fn run(&self, domain: Option<&str>) -> Option<LoadedActiveBoost> {
        load_active_seams(self, domain)
    }
    fn entry(&self, boost_entries: Vec<(&str, ())>, active: Option<&str>) {
        *self.view.borrow_mut() = Some(LoadActiveDomainEntry {
            boost_entries: boost_entries
                .into_iter()
                .map(|(k, _)| (k.to_string(), BoostEntry))
                .collect(),
            active_boost_id: active.map(str::to_string),
        });
    }
}

/// The seam wiring (extracted to keep the call chain readable): the
/// creator is the REAL `create_new_boost` (Q0537) with recorder
/// seams; the view seam returns the configured entry and LOGS the raw
/// domain (the raw-flow witness).
fn load_active_seams(h: &Harness, domain: Option<&str>) -> Option<LoadedActiveBoost> {
    rewritten_rust::zen::boosts::load_active_boost_from_store(
        domain,
        |msg| h.errors.borrow_mut().push(msg.to_string()),
        |d| {
            h.view_calls.borrow_mut().push(format!("{:?}", d));
            h.view.borrow().clone()
        },
        |d| {
            h.create_calls.set(h.create_calls.get() + 1);
            create_new_boost(
                d,
                |msg| h.errors.borrow_mut().push(msg.to_string()),
                || {
                    h.uuid.set(h.uuid.get() + 1);
                    format!("uuid-{}", h.uuid.get())
                },
                |_| {},
                |_, _, _| {},
            )
        },
    )
}

#[test]
fn unit_absent_entry_null() {
    // Probe P7/P13: the entry absent → null; create NOT called.
    let h = Harness::default();
    let got = h.run(Some("absent"));
    assert!(got.is_none());
    assert_eq!(h.create_calls.get(), 0);
    assert!(h.errors.borrow().is_empty());
    assert_eq!(*h.view_calls.borrow(), vec!["Some(\"absent\")".to_string()]);
}

#[test]
fn unit_empty_map_created_wired() {
    // Probe P8: the empty map (size === 0) → the REAL create_new_boost
    // result AS-IS (uuid id, verbatim domain, fresh entry).
    let h = Harness::default();
    h.entry(vec![], None);
    let got = h.run(Some("d"));
    assert_eq!(
        got,
        Some(LoadedActiveBoost::Created(Box::new(CreatedBoost {
            id: "uuid-1".to_string(),
            domain: Some("d".to_string()),
            boost_entry: get_empty_boost_entry(),
        })))
    );
    assert_eq!(h.create_calls.get(), 1);
}

#[test]
fn unit_active_branch_record() {
    // Probe P9: has(activeBoostId) → the record with the STORED entry
    // (opaque marker — structural witness) + the verbatim id/domain.
    let h = Harness::default();
    h.entry(vec![("a1", ())], Some("a1"));
    let got = h.run(Some("d"));
    assert_eq!(
        got,
        Some(LoadedActiveBoost::Active {
            id: Some("a1".to_string()),
            domain: Some("d".to_string()),
            boost_entry: BoostEntry,
        })
    );
    assert_eq!(h.create_calls.get(), 0);
}

#[test]
fn edge_null_active_id_nonempty() {
    // Probe P10: activeBoostId null + a NON-empty map → has(null) is
    // false → null (the Rust Option skip mirrors; NOT the empty-map
    // create branch).
    let h = Harness::default();
    h.entry(vec![("x", ())], None);
    let got = h.run(Some("d"));
    assert!(got.is_none());
    assert_eq!(h.create_calls.get(), 0);
}

#[test]
fn edge_active_id_missing_from_map() {
    // Probe P11: activeBoostId set but NOT in the map → the has-gate
    // fails → null (falls through; no create).
    let h = Harness::default();
    h.entry(vec![("other", ())], Some("gone"));
    let got = h.run(Some("d"));
    assert!(got.is_none());
    assert_eq!(h.create_calls.get(), 0);
}

#[test]
fn unit_guard_domain_continues() {
    // Probe P12: the falsy domain logs DOMAIN_EXPECTED_ERROR and the
    // sequence CONTINUES (the view seam receives the RAW None — the
    // log witnesses); the entry absent → null.
    let h = Harness::default();
    let got = h.run(None);
    assert!(got.is_none());
    assert_eq!(*h.errors.borrow(), vec![DOMAIN_EXPECTED_ERROR.to_string()]);
    assert_eq!(*h.view_calls.borrow(), vec!["None".to_string()]);
}

#[test]
fn family_pin_creator_guard_null() {
    // The falsy domain + the EMPTY map branch: the guard logs, the
    // empty branch calls the wired creator, whose own falsy guard
    // yields null (probe P6/P8 composition — the JSDoc's object|null
    // reality; two domain errors total).
    let h = Harness::default();
    h.entry(vec![], None);
    let got = h.run(None);
    assert!(got.is_none());
    assert_eq!(
        *h.errors.borrow(),
        vec![
            DOMAIN_EXPECTED_ERROR.to_string(),
            DOMAIN_EXPECTED_ERROR.to_string()
        ]
    );
    assert_eq!(h.create_calls.get(), 1);
}

#[test]
fn security_thousand_absent_calls() {
    // Probe P13: 1000 absent-domain calls — null every time, create
    // NEVER called, no errors (the counter witness).
    let h = Harness::default();
    for k in 0..1000 {
        assert!(h.run(Some(&format!("dom-{k}"))).is_none());
    }
    assert_eq!(h.create_calls.get(), 0);
    assert_eq!(h.view_calls.borrow().len(), 1000);
    assert!(h.errors.borrow().is_empty());
}
