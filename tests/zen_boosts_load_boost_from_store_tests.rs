// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `loadBoostFromStore(domain, id)` —
// `src/zen/boosts/ZenBoostsManager.sys.mjs:288` (Q0540): both guards
// CONTINUE (domain-then-id order), the has-branch returns the STORED
// entry, the created-branch returns createNewBoost AS-IS, the
// falsy-domain route yields the creator's null. Probe pins
// (/tmp/opencode/b105_probe.js P1/P2/P345/P6; Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::manager_ops::{DOMAIN_EXPECTED_ERROR, ID_EXPECTED_ERROR};
use rewritten_rust::zen::boosts::{
    create_new_boost, get_empty_boost_entry, BoostEntry, CreatedBoost, LoadedBoost,
};
use std::cell::Cell;
use std::cell::RefCell;
use std::collections::HashMap;

/// The recording harness: the registeredDomains stand-in (domain →
/// id → stored marker), the raw-argument call order log, the console
/// errors and the uuid counter (the P1/P2/P345 witness). The stored
/// value is the OPAQUE BoostEntry marker (ZST — the identity witness
/// is structural: the call log + the record construction; the value
/// flows through the get seam untouched).
#[derive(Default)]
struct Harness {
    registry: RefCell<HashMap<String, HashMap<String, BoostEntry>>>,
    errors: RefCell<Vec<String>>,
    order: RefCell<Vec<String>>,
    uuid: Cell<usize>,
}

impl Harness {
    fn run(&self, domain: Option<&str>, id: Option<&str>) -> Option<LoadedBoost> {
        load_boost_from_store_seams(self, domain, id)
    }
    fn has_boost(&self, domain: Option<&str>, id: Option<&str>) -> bool {
        match (domain, id) {
            (Some(d), Some(i)) => self
                .registry
                .borrow()
                .get(d)
                .map(|m| m.contains_key(i))
                .unwrap_or(false),
            // falsy id/domain: JS Map.has(null/undefined) is false on
            // the string-keyed map (the "" key IS matchable — pinned
            // in the edge test below).
            _ => false,
        }
    }
}

/// The seam wiring (extracted to keep the call chain readable): the
/// creator is the REAL `create_new_boost` (Q0537) with recorder seams.
fn load_boost_from_store_seams(
    h: &Harness,
    domain: Option<&str>,
    id: Option<&str>,
) -> Option<LoadedBoost> {
    rewritten_rust::zen::boosts::load_boost_from_store(
        domain,
        id,
        |msg| h.errors.borrow_mut().push(msg.to_string()),
        |d| {
            h.order.borrow_mut().push(format!("getOrCreate:{:?}", d));
            if let Some(dom) = d {
                h.registry.borrow_mut().entry(dom.to_string()).or_default();
            }
        },
        |d, i| {
            h.order.borrow_mut().push(format!("has:{:?},{:?}", d, i));
            h.has_boost(d, i)
        },
        |d, i| {
            h.order.borrow_mut().push(format!("get:{:?},{:?}", d, i));
            BoostEntry
        },
        |d| {
            h.order.borrow_mut().push(format!("create:{:?}", d));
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
fn unit_existing_branch_record() {
    // Probe P1: has(id) true → the record with the STORED entry +
    // the raw id/domain; NO create.
    let h = Harness::default();
    h.registry.borrow_mut().insert(
        "d".to_string(),
        HashMap::from([("i1".to_string(), BoostEntry)]),
    );
    let got = h.run(Some("d"), Some("i1"));
    assert_eq!(
        got,
        Some(LoadedBoost::Existing {
            id: Some("i1".to_string()),
            domain: Some("d".to_string()),
            boost_entry: BoostEntry,
        })
    );
    assert_eq!(
        *h.order.borrow(),
        vec![
            "getOrCreate:Some(\"d\")".to_string(),
            "has:Some(\"d\"),Some(\"i1\")".to_string(),
            "get:Some(\"d\"),Some(\"i1\")".to_string(),
        ]
    );
    assert!(h.errors.borrow().is_empty());
}

#[test]
fn unit_created_branch_wired_creator() {
    // Probe P2: has false → the REAL create_new_boost result AS-IS
    // (the wired creator: uuid id, verbatim domain, fresh entry).
    let h = Harness::default();
    h.registry
        .borrow_mut()
        .insert("d".to_string(), HashMap::new());
    let got = h.run(Some("d"), Some("missing"));
    assert_eq!(
        got,
        Some(LoadedBoost::Created(Box::new(CreatedBoost {
            id: "uuid-1".to_string(),
            domain: Some("d".to_string()),
            boost_entry: get_empty_boost_entry(),
        })))
    );
    assert_eq!(h.uuid.get(), 1);
}

#[test]
fn unit_guard_domain_continues() {
    // Probe P3/P6: the falsy domain logs DOMAIN_EXPECTED_ERROR and
    // the sequence CONTINUES (getOrCreate/has/create fire with the
    // RAW None — the order log witnesses); the no-entry route yields
    // the creator's own null (its guard logs a SECOND domain error).
    let h = Harness::default();
    let got = h.run(None, Some("i1"));
    assert!(got.is_none());
    assert_eq!(
        *h.errors.borrow(),
        vec![
            DOMAIN_EXPECTED_ERROR.to_string(),
            DOMAIN_EXPECTED_ERROR.to_string()
        ]
    );
    assert!(h.order.borrow().iter().any(|o| o == "getOrCreate:None"));
    assert!(h
        .order
        .borrow()
        .iter()
        .any(|o| o.starts_with("create:None")));
}

#[test]
fn unit_guard_id_continues() {
    // Probe P4: the falsy id logs ID_EXPECTED_ERROR and CONTINUES —
    // has fires with the raw None (false), the created branch runs
    // with the TRUTHY domain (the creator succeeds).
    let h = Harness::default();
    h.registry.borrow_mut().insert(
        "d".to_string(),
        HashMap::from([("i1".to_string(), BoostEntry)]),
    );
    let got = h.run(Some("d"), None);
    assert_eq!(*h.errors.borrow(), vec![ID_EXPECTED_ERROR.to_string()]);
    assert!(h.order.borrow().iter().any(|o| o == "has:Some(\"d\"),None"));
    assert!(matches!(got, Some(LoadedBoost::Created(_))));
}

#[test]
fn edge_both_guards_order() {
    // Probe P345: both guards fire, domain-THEN-id, and the sequence
    // continues to the end (the creator's falsy guard adds the third
    // error; the result is None).
    let h = Harness::default();
    let got = h.run(None, None);
    assert!(got.is_none());
    assert_eq!(
        *h.errors.borrow(),
        vec![
            DOMAIN_EXPECTED_ERROR.to_string(),
            ID_EXPECTED_ERROR.to_string(),
            DOMAIN_EXPECTED_ERROR.to_string(),
        ]
    );
    assert_eq!(
        *h.order.borrow(),
        vec![
            "getOrCreate:None".to_string(),
            "has:None,None".to_string(),
            "create:None".to_string(),
        ]
    );
}

#[test]
fn edge_empty_string_key_is_existing() {
    // The "" domain key IS matchable (JS Map.has("") with an "" key —
    // the DomainBoost verbatim precedent: the empty string stays
    // Some("")). The guard still LOGS (falsy), yet the existing
    // branch wins (has true).
    let h = Harness::default();
    h.registry.borrow_mut().insert(
        String::new(),
        HashMap::from([("i1".to_string(), BoostEntry)]),
    );
    let got = h.run(Some(""), Some("i1"));
    assert_eq!(*h.errors.borrow(), vec![DOMAIN_EXPECTED_ERROR.to_string()]);
    assert_eq!(
        got,
        Some(LoadedBoost::Existing {
            id: Some("i1".to_string()),
            domain: Some(String::new()),
            boost_entry: BoostEntry,
        })
    );
}

#[test]
fn purity_repeated_calls_identical() {
    // Repeated identical calls give identical results (the unit is
    // stateless; the registry is caller state).
    let h = Harness::default();
    h.registry.borrow_mut().insert(
        "d".to_string(),
        HashMap::from([("i1".to_string(), BoostEntry)]),
    );
    let first = h.run(Some("d"), Some("i1"));
    let second = h.run(Some("d"), Some("i1"));
    assert_eq!(first, second);
    assert!(matches!(first, Some(LoadedBoost::Existing { .. })));
}

#[test]
fn security_thousand_existing_calls() {
    // 1000 identical existing-branch calls — total: every seam fires
    // the expected count, no crash, no errors (truthy arguments).
    let h = Harness::default();
    h.registry.borrow_mut().insert(
        "d".to_string(),
        HashMap::from([("i1".to_string(), BoostEntry)]),
    );
    for _ in 0..1000 {
        assert!(matches!(
            h.run(Some("d"), Some("i1")),
            Some(LoadedBoost::Existing { .. })
        ));
    }
    let order = h.order.borrow();
    assert_eq!(
        order
            .iter()
            .filter(|o| o.starts_with("getOrCreate"))
            .count(),
        1000
    );
    assert_eq!(order.iter().filter(|o| o.starts_with("has:")).count(), 1000);
    assert_eq!(order.iter().filter(|o| o.starts_with("get:")).count(), 1000);
    assert_eq!(order.iter().filter(|o| o.starts_with("create:")).count(), 0);
    assert!(h.errors.borrow().is_empty());
}
