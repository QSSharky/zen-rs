// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `connectObserver(observerId)` —
// `src/zen/common/modules/ZenHasPolyfill.mjs:75` (Q0746 — the
// ZenHasPolyfill registry-pair half of B226; the sibling
// `disconnectObserver()` (Q0745, :68) is covered by
// zen_has_polyfill_disconnect_observer_tests.rs).
// Citation: ZenHasPolyfill.mjs:75 — the queue row Q0746 (own line,
// exact, no range). Pins from probe b226_probe.js C1-C8 (Node
// host-language reimplementation; NOT original-code runs). The
// registry is host state — the tests witness the port in ISOLATION
// (slice input = host snapshot; the opaque carriers ride HOST tags
// for identity witnesses; the options literal is PORT-SIDE data —
// the three booleans VERBATIM, the filter leg is the ternary).
// Complexity 13 ≤ 20 — the floor-7 test set (the GOAL §3 rule);
// C1-C8 pins fold into 7 tests (C3+C4 — the filter ternary — share
// one test).
use rewritten_rust::zen::compact_mode::has_polyfill_observer::{
    connect_observer, ObserveOptions, PolyfillElementHandle, PolyfillObserverHandle,
    PolyfillObserverRecord,
};
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

// Registry entry with HOST tags on the opaque handles.
fn record(id: u64, obs_tag: u64, el_tag: u64, filter: Vec<&str>) -> PolyfillObserverRecord {
    PolyfillObserverRecord {
        id,
        observer: PolyfillObserverHandle(obs_tag),
        element: PolyfillElementHandle(el_tag),
        attribute_filter: filter.into_iter().map(String::from).collect(),
    }
}

// The witness leg: records the receiver tag, the element tag and
// the options shape (the receiver-first order mirrors
// observer.observer.observe(observer.element, OPTIONS)).
fn witness(
    log: &Log,
) -> impl FnOnce(&PolyfillObserverHandle, &PolyfillElementHandle, &ObserveOptions) {
    let l = log.clone();
    move |obs, el, opts| {
        l.borrow_mut().push(format!(
            "observe:{}:{}:{}:{}:{}:{}",
            obs.0,
            el.0,
            opts.child_list,
            opts.subtree,
            opts.attributes,
            opts.attribute_filter.is_some()
        ));
    }
}

// C1: found -> the leg fires; the THREE booleans VERBATIM true;
// the receiver + element tags ride from the found record.
#[test]
fn t1_options_verbatim() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let records = [record(1, 700, 800, vec!["open"])];
    connect_observer(&records, 1, witness(&log));
    assert_eq!(
        log.borrow().join(","),
        "observe:700:800:true:true:true:true",
        "receiver/element tags + the three VERBATIM booleans + Some(filter)"
    );
}

// C2: not found -> the leg is NOT called.
#[test]
fn t2_not_found() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let records = [record(1, 700, 800, vec![])];
    connect_observer(&records, 2, witness(&log));
    assert!(log.borrow().is_empty(), "absent id -> NO observe call");
}

// C3+C4: the attributeFilter TERNARY — an EMPTY array maps to
// undefined = None (NOT to an empty array); a NON-EMPTY array rides
// by content.
#[test]
fn t3_filter_ternary() {
    let log_empty: Log = Rc::new(RefCell::new(Vec::new()));
    let records_empty = [record(1, 700, 800, vec![])];
    let l = log_empty.clone();
    connect_observer(&records_empty, 1, move |_obs, _el, opts| {
        l.borrow_mut().push(format!("{:?}", opts.attribute_filter));
    });
    assert_eq!(
        log_empty.borrow().join(","),
        "None",
        "empty filter -> undefined = None (probe C3)"
    );
    let log_full: Log = Rc::new(RefCell::new(Vec::new()));
    let records_full = [record(1, 700, 800, vec!["open", "panelopen"])];
    let l2 = log_full.clone();
    connect_observer(&records_full, 1, move |_obs, _el, opts| {
        l2.borrow_mut().push(format!("{:?}", opts.attribute_filter));
    });
    assert_eq!(
        log_full.borrow().join(","),
        r#"Some(["open", "panelopen"])"#,
        "non-empty filter rides by content (probe C4)"
    );
}

// C5: DUPLICATE ids -> find takes the FIRST.
#[test]
fn t5_duplicate_first_wins() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let records = [record(5, 500, 1000, vec![]), record(5, 501, 1001, vec![])];
    connect_observer(&records, 5, witness(&log));
    assert_eq!(
        log.borrow().join(","),
        "observe:500:1000:true:true:true:false",
        "find takes the FIRST match"
    );
}

// C6: element identity — the leg receives the FOUND record's
// element handle (host tag witness).
#[test]
fn t6_element_identity() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let records = [record(1, 700, 800, vec![]), record(2, 701, 801, vec![])];
    connect_observer(&records, 2, witness(&log));
    let joined = log.borrow().join(",");
    assert!(
        joined.contains(":801:"),
        "the element tag of the FOUND record (id 2) rides; got {joined}"
    );
}

// C7: receiver identity — the leg's receiver is the FOUND record's
// observer handle (NOT the other record's).
#[test]
fn t7_receiver_identity() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let records = [record(1, 700, 800, vec![]), record(2, 701, 801, vec![])];
    connect_observer(&records, 1, witness(&log));
    let joined = log.borrow().join(",");
    assert!(
        joined.starts_with("observe:700:"),
        "the receiver is the FOUND record's observer (id 1); got {joined}"
    );
}

// C8: PURE — two identical runs equal (join-discipline).
#[test]
fn t8_pure() {
    let run = || {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let records = [record(1, 700, 800, vec!["open"])];
        connect_observer(&records, 1, witness(&log));
        let joined = log.borrow().join("|");
        (joined)
    };
    let r1 = run();
    let r2 = run();
    assert_eq!(r1, r2);
    assert_eq!(r1, "observe:700:800:true:true:true:true");
}
