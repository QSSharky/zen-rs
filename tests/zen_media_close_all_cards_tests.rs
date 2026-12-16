// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `closeAllCards()` —
// `src/zen/media/ZenMediaController.sys.mjs:654` (Q1946): the
// destroy sweep in insertion order. Pins from probe b110_probe.js
// P6 (Node v24 host-language reimplementation with recording
// harness; NOT original-code runs).
use rewritten_rust::zen::media::{close_all_cards, uninit};
use std::cell::RefCell;

#[derive(Default)]
struct Harness {
    log: RefCell<Vec<String>>,
}

#[test]
fn unit_destroy_insertion_order() {
    // P6a: every card is destroyed in the collection's insertion
    // order.
    let h = Harness::default();
    close_all_cards(&[1, 2, 3], |c| {
        h.log.borrow_mut().push(format!("destroy:{c}"))
    });
    assert_eq!(
        *h.log.borrow(),
        vec![
            "destroy:1".to_string(),
            "destroy:2".to_string(),
            "destroy:3".to_string()
        ]
    );
}

#[test]
fn edge_empty_collection_noop() {
    // P6b: the empty collection — zero seam calls.
    let h = Harness::default();
    close_all_cards(&[], |_| panic!("destroy on empty"));
    assert!(h.log.borrow().is_empty());
}

#[test]
fn unit_snapshot_survives_midloop_mutation() {
    // P6c: the original's `Array.from` SNAPSHOT protects against
    // mid-loop mutation — a destroy that deletes from the Map still
    // visits EVERY snapshot card. The slice input is inherently a
    // snapshot; the witness: a "hostile" seam that mutates caller
    // state cannot skip cards.
    let h = Harness::default();
    let live = std::cell::RefCell::new(vec![1_u64, 2]);
    close_all_cards(&[1, 2], |c| {
        // Hostile mid-loop mutation of the caller's own state
        // (`RefCell`: the seam is `impl Fn`):
        live.borrow_mut().retain(|&x| x != c);
        h.log.borrow_mut().push(format!("destroy:{c}"))
    });
    assert!(live.borrow().is_empty()); // the mutation "worked"...
    assert_eq!(h.log.borrow().len(), 2); // ...yet both cards were visited
}

#[test]
fn unit_single_card() {
    // A one-card collection: one destroy.
    let h = Harness::default();
    close_all_cards(&[7], |c| h.log.borrow_mut().push(format!("destroy:{c}")));
    assert_eq!(*h.log.borrow(), vec!["destroy:7".to_string()]);
}

#[test]
fn family_twin_vs_uninit() {
    // The family pin: closeAllCards DESTROYS per card (no clear —
    // the collection survives); uninit TEARDOWN+REMOVE per card and
    // THEN clears. Different lifecycles, same iteration shape.
    let h = Harness::default();
    let mut clear_calls = 0;
    close_all_cards(&[1], |c| h.log.borrow_mut().push(format!("destroy:{c}")));
    uninit(
        &[1],
        |c| h.log.borrow_mut().push(format!("teardown:{c}")),
        |c| h.log.borrow_mut().push(format!("remove:{c}")),
        || clear_calls += 1,
    );
    assert_eq!(
        *h.log.borrow(),
        vec![
            "destroy:1".to_string(),
            "teardown:1".to_string(),
            "remove:1".to_string()
        ]
    );
    assert_eq!(clear_calls, 1); // only uninit clears
}

#[test]
fn purity_repeated_calls_identical() {
    // Repeated identical calls — identical logs.
    let h = Harness::default();
    close_all_cards(&[1, 2], |c| h.log.borrow_mut().push(format!("destroy:{c}")));
    let first = h.log.borrow().clone();
    close_all_cards(&[1, 2], |c| h.log.borrow_mut().push(format!("destroy:{c}")));
    assert_eq!(h.log.borrow().len(), first.len() * 2);
    assert_eq!(h.log.borrow()[0], h.log.borrow()[2]);
}

#[test]
fn security_no_surface() {
    // The domain is &[u64] + one Fn seam: no injection surface; the
    // sweep is total; hostile handles are inert data.
    let h = Harness::default();
    close_all_cards(&[u64::MAX, 0], |c| {
        h.log.borrow_mut().push(format!("destroy:{c}"))
    });
    assert_eq!(h.log.borrow().len(), 2);
}
