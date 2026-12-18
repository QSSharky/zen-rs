// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `async loadBoost(domain)` —
// `src/zen/boosts/ZenBoostsEditor.mjs:1746` (Q0520 — size 12):
// `const boost = gZenBoostsManager.loadActiveBoostFromStore(domain);
// this.currentBoostData = boost.boostEntry.boostData; this.boostInfo =
// { domain, id: boost.id }; gZenBoostsManager.saveBoostToStore(boost);
// await this.initCodeEditor(); this.updateAllVisuals();` — ONE seam resolves
// the load call + its two property reads host-side (the registered_boost_for_domain
// rideback precedent); the domain rides RAW; the SIX-step order is port-side.
// Pins from probe b250_probe.js L1–L6 (Node v24 host-language reimplementation;
// NOT original-code runs).
use rewritten_rust::zen::boosts::load_boost;
use std::cell::RefCell;

/// The IN-TEST recorder — a six-leg order witness with value capture.
struct Rec {
    order: RefCell<Vec<String>>,
}

impl Rec {
    fn new() -> Rec {
        Rec {
            order: RefCell::new(Vec::new()),
        }
    }
    fn leg(&self, name: &str) {
        self.order.borrow_mut().push(name.to_string());
    }
}

fn run(domain: Option<&str>, triple: (u64, u64, String), rec: &Rec) {
    load_boost(
        domain,
        |dom| {
            rec.leg(&format!("load:{dom:?}"));
            triple
        },
        |data| rec.leg(&format!("set_data:{data}")),
        |dom, id| rec.leg(&format!("set_info:{dom:?}:{id}")),
        |handle| rec.leg(&format!("save:{handle}")),
        || rec.leg("init"),
        || rec.leg("visuals"),
    );
}

#[test]
fn unit_leg_order_six_steps() {
    // L1: load → set data → set info → save → init → visuals (the JS
    // statement order — the load seam records its own leg for the witness).
    let rec = Rec::new();
    run(Some("example.com"), (7, 42, "uuid-1".to_string()), &rec);
    assert_eq!(
        *rec.order.borrow(),
        vec![
            "load:Some(\"example.com\")",
            "set_data:42",
            "set_info:Some(\"example.com\"):uuid-1",
            "save:7",
            "init",
            "visuals"
        ]
    );
}

#[test]
fn unit_raw_null_domain_flows() {
    // L3: the null domain rides RAW into the load seam (the Q0541
    // console.error path is host-side). The recorder carries OWNED data —
    // the closure-parameter borrow must not escape the RefCell (E0521).
    let seen = RefCell::new(Vec::<Option<String>>::new());
    load_boost(
        None,
        |dom| {
            seen.borrow_mut().push(dom.map(|s| s.to_string()));
            (7, 42, "uuid-1".to_string())
        },
        |_| (),
        |_, _| (),
        |_| (),
        || (),
        || (),
    );
    assert_eq!(*seen.borrow(), vec![None]);
}

#[test]
fn unit_raw_empty_domain_flows() {
    // L3b: the empty-string domain also rides RAW (falsy load-position).
    let seen = RefCell::new(Vec::<Option<String>>::new());
    load_boost(
        Some(""),
        |dom| {
            seen.borrow_mut().push(dom.map(|s| s.to_string()));
            (7, 42, "uuid-1".to_string())
        },
        |_| (),
        |_, _| (),
        |_| (),
        || (),
        || (),
    );
    assert_eq!(*seen.borrow(), vec![Some(String::new())]);
}

#[test]
fn unit_save_leg_same_handle() {
    // L4: the saveBoostToStore leg receives the SAME resolved handle.
    let rec = Rec::new();
    run(Some("d.com"), (9, 42, "uuid-9".to_string()), &rec);
    assert!(rec.order.borrow().contains(&"save:9".to_string()));
}

#[test]
fn unit_init_exactly_once() {
    // L5: the initCodeEditor await-leg runs exactly once per call (the await
    // itself is host-side — the B239 async-timing convention).
    let calls = std::cell::Cell::new(0);
    load_boost(
        Some("d.com"),
        |_| (9, 42, "uuid".to_string()),
        |_| (),
        |_, _| (),
        |_| (),
        || calls.set(calls.get() + 1),
        || (),
    );
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_boost_info_raw_domain_resolved_id() {
    // L2: the boostInfo carrier write takes the RAW domain + the RESOLVED id.
    let rec = Rec::new();
    run(Some("d.com"), (9, 42, "uuid-9".to_string()), &rec);
    assert!(rec
        .order
        .borrow()
        .contains(&"set_info:Some(\"d.com\"):uuid-9".to_string()));
}

#[test]
fn unit_data_handle_rides_set_leg() {
    // L6: the resolved boostData handle flows into the set_current_boost_data
    // leg (the chain read is host-side — rideback precedent).
    let rec = Rec::new();
    run(Some("d.com"), (9, 42, "uuid-9".to_string()), &rec);
    assert_eq!(rec.order.borrow()[1], "set_data:42");
}

#[test]
fn purity_1000_order_stability() {
    // Purity x1000: the six-leg order is STABLE across the domain/handle
    // spread — no drift, no reordering (the i%4 domain spread covers
    // None/""/two domains).
    for i in 0..1000 {
        let domain = match i % 4 {
            0 => None,
            1 => Some(""),
            2 => Some("a.com"),
            _ => Some("b.com"),
        };
        let rec = Rec::new();
        run(domain, (i as u64, i as u64 + 1, format!("uuid-{i}")), &rec);
        assert_eq!(rec.order.borrow().len(), 6, "case {i}");
        assert_eq!(
            rec.order.borrow()[5],
            "visuals",
            "case {i}: visuals closes the order"
        );
    }
}
