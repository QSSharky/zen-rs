// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `disconnectObserver(observerId)` —
// `src/zen/common/modules/ZenHasPolyfill.mjs:68` (Q0745 — the
// ZenHasPolyfill registry-pair half of B226; the sibling
// `connectObserver()` (Q0746, :75) is covered by
// zen_has_polyfill_connect_observer_tests.rs).
// Citation: ZenHasPolyfill.mjs:68 — the queue row Q0745 (own line,
// exact, no range). Pins from probe b226_probe.js D1-D7 (Node
// host-language reimplementation; NOT original-code runs). The
// registry is host state — the tests witness the port in ISOLATION
// (slice input = host snapshot; the handles are opaque carriers with
// HOST tags — the payload rides for identity witnesses, the port
// never inspects it).
// Complexity 6 ≤ 20 — the floor-7 test set (the GOAL §3 rule);
// D1-D7 pins fold into 7 tests (D7: the JS strict-equality oracle is
// probe-side; the typed u64 domain mirrors `==`).
use rewritten_rust::zen::compact_mode::has_polyfill_observer::{
    disconnect_observer, PolyfillElementHandle, PolyfillObserverHandle, PolyfillObserverRecord,
};
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

// Registry entry with HOST tags on the opaque handles (the port
// never inspects the payload — the witnesses compare the tags).
fn record(id: u64, obs_tag: u64, el_tag: u64) -> PolyfillObserverRecord {
    PolyfillObserverRecord {
        id,
        observer: PolyfillObserverHandle(obs_tag),
        element: PolyfillElementHandle(el_tag),
        attribute_filter: Vec::new(),
    }
}

// D1: found at index 1 -> the disconnect leg fires with THAT
// record's observer handle (the `this.observers[index].observer`
// reach — identity via the host tag).
#[test]
fn t1_found_identity() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    let records = [record(0, 100, 200), record(7, 700, 800)];
    disconnect_observer(&records, 7, move |handle| {
        l.borrow_mut().push(format!("disconnect:{}", handle.0));
    });
    assert_eq!(
        log.borrow().join(","),
        "disconnect:700",
        "the FOUND record's handle rides; ONE call"
    );
}

// D2: not found -> the leg is NOT called (the strict guard blocks).
#[test]
fn t2_not_found() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    let records = [record(3, 300, 400)];
    disconnect_observer(&records, 99, move |handle| {
        l.borrow_mut().push(format!("disconnect:{}", handle.0));
    });
    assert!(log.borrow().is_empty(), "absent id -> NO disconnect call");
}

// D3: DUPLICATE ids -> findIndex takes the FIRST (order semantics).
#[test]
fn t3_duplicate_first_wins() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    let records = [record(5, 500, 1000), record(5, 501, 1001)];
    disconnect_observer(&records, 5, move |handle| {
        l.borrow_mut().push(format!("disconnect:{}", handle.0));
    });
    assert_eq!(
        log.borrow().join(","),
        "disconnect:500",
        "findIndex takes the FIRST match"
    );
}

// D4: empty records -> NOT called.
#[test]
fn t4_empty_records() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    let records: [PolyfillObserverRecord; 0] = [];
    disconnect_observer(&records, 0, move |handle| {
        l.borrow_mut().push(format!("disconnect:{}", handle.0));
    });
    assert!(log.borrow().is_empty(), "empty registry -> NO call");
}

// D5: BOUNDARY — a match at index 0 FIRES (the guard is STRICT
// `index !== -1`, NOT truthiness: 0 is falsy in JS, the guard is
// strict).
#[test]
fn t5_index_zero_fires() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    let records = [record(0, 11, 22), record(9, 33, 44)];
    disconnect_observer(&records, 0, move |handle| {
        l.borrow_mut().push(format!("disconnect:{}", handle.0));
    });
    assert_eq!(
        log.borrow().join(","),
        "disconnect:11",
        "index-0 match FIRES (strict guard)"
    );
}

// D6: PURE — two identical runs equal (join-discipline).
#[test]
fn t6_pure() {
    let run = || {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let l = log.clone();
        let records = [record(2, 200, 300)];
        disconnect_observer(&records, 2, move |handle| {
            l.borrow_mut().push(format!("disconnect:{}", handle.0));
        });
        let joined = log.borrow().join("|");
        (joined)
    };
    let r1 = run();
    let r2 = run();
    assert_eq!(r1, r2);
    assert_eq!(r1, "disconnect:200");
}

// D7: id MISMATCH -> NOT called. The JS strict-equality oracle
// (`o.id === observerId` — probe D7 pins '5' vs 5 cross-type) is
// probe-side; the typed u64 domain makes a cross-type comparison
// impossible — the port mirrors `==` on u64.
#[test]
fn t7_id_mismatch() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    let records = [record(5, 500, 1000)];
    disconnect_observer(&records, 6, move |handle| {
        l.borrow_mut().push(format!("disconnect:{}", handle.0));
    });
    assert!(log.borrow().is_empty(), "mismatched id -> NO call");
}
