// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `uninit()` —
// `src/zen/media/ZenMediaController.sys.mjs:646` (Q1945): the
// per-card teardown+remove interleaving + the UNCONDITIONAL
// collection clear. Pins from probe b110_probe.js P5 (Node v24
// host-language reimplementation with recording harness; NOT
// original-code runs).
use rewritten_rust::zen::media::uninit;
use std::cell::RefCell;

#[derive(Default)]
struct Harness {
    log: RefCell<Vec<String>>,
    clear_calls: RefCell<usize>,
}

#[test]
fn unit_per_card_interleave() {
    // P5a: teardown+remove PER CARD in order (teardown:1, remove:1,
    // teardown:2, remove:2 — NOT all-teardowns-then-all-removes).
    let h = Harness::default();
    uninit(
        &[1, 2],
        |c| h.log.borrow_mut().push(format!("teardown:{c}")),
        |c| h.log.borrow_mut().push(format!("remove:{c}")),
        || *h.clear_calls.borrow_mut() += 1,
    );
    assert_eq!(
        *h.log.borrow(),
        vec![
            "teardown:1".to_string(),
            "remove:1".to_string(),
            "teardown:2".to_string(),
            "remove:2".to_string()
        ]
    );
}

#[test]
fn unit_clear_fires_once() {
    // P5b: the collection clear runs exactly once per uninit.
    let h = Harness::default();
    uninit(
        &[1, 2, 3],
        |_| {},
        |_| {},
        || *h.clear_calls.borrow_mut() += 1,
    );
    assert_eq!(*h.clear_calls.borrow(), 1);
}

#[test]
fn edge_empty_clear_still_fires() {
    // P5c: the EMPTY collection — the loop is a no-op, yet the clear
    // STILL runs (unconditional — the seam fires exactly once).
    let h = Harness::default();
    uninit(
        &[],
        |_| panic!("teardown on empty"),
        |_| panic!("remove on empty"),
        || *h.clear_calls.borrow_mut() += 1,
    );
    assert_eq!(*h.clear_calls.borrow(), 1);
    assert!(h.log.borrow().is_empty());
}

#[test]
fn unit_single_card() {
    // A one-card collection: one teardown + one remove + clear.
    let h = Harness::default();
    uninit(
        &[7],
        |c| h.log.borrow_mut().push(format!("teardown:{c}")),
        |c| h.log.borrow_mut().push(format!("remove:{c}")),
        || *h.clear_calls.borrow_mut() += 1,
    );
    assert_eq!(
        *h.log.borrow(),
        vec!["teardown:7".to_string(), "remove:7".to_string()]
    );
    assert_eq!(*h.clear_calls.borrow(), 1);
}

#[test]
fn unit_large_collection_order() {
    // The interleaving holds at scale (100 cards — 200 log entries,
    // strictly alternating).
    let h = Harness::default();
    let cards: Vec<u64> = (0..100).collect();
    uninit(
        &cards,
        |c| h.log.borrow_mut().push(format!("teardown:{c}")),
        |c| h.log.borrow_mut().push(format!("remove:{c}")),
        || *h.clear_calls.borrow_mut() += 1,
    );
    let log = h.log.borrow();
    assert_eq!(log.len(), 200);
    for (i, entry) in log.iter().enumerate() {
        let card = (i / 2) as u64;
        let expected = if i % 2 == 0 {
            format!("teardown:{card}")
        } else {
            format!("remove:{card}")
        };
        assert_eq!(*entry, expected);
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // Repeated calls — identical logs; the clear is per-call.
    let h = Harness::default();
    uninit(
        &[1],
        |c| h.log.borrow_mut().push(format!("teardown:{c}")),
        |c| h.log.borrow_mut().push(format!("remove:{c}")),
        || *h.clear_calls.borrow_mut() += 1,
    );
    uninit(
        &[1],
        |c| h.log.borrow_mut().push(format!("teardown:{c}")),
        |c| h.log.borrow_mut().push(format!("remove:{c}")),
        || *h.clear_calls.borrow_mut() += 1,
    );
    assert_eq!(h.log.borrow().len(), 4);
    assert_eq!(*h.clear_calls.borrow(), 2);
}

#[test]
fn security_no_surface() {
    // The domain is &[u64] + three seams: no injection surface; the
    // sweep is total; hostile handles are inert data.
    let h = Harness::default();
    uninit(
        &[u64::MAX, 0],
        |c| h.log.borrow_mut().push(format!("teardown:{c}")),
        |c| h.log.borrow_mut().push(format!("remove:{c}")),
        || *h.clear_calls.borrow_mut() += 1,
    );
    assert_eq!(h.log.borrow().len(), 4);
    assert_eq!(*h.clear_calls.borrow(), 1);
}
