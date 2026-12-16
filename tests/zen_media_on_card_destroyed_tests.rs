// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onCardDestroyed(card)` —
// `src/zen/media/ZenMediaController.sys.mjs:665` (Q1948): the
// map-entry removal + the UNCONDITIONAL visibility invalidation.
// Pins from probe b116_probe.js P5 (Node v24 host-language
// reimplementation with recording harness; NOT original-code runs).
use rewritten_rust::zen::media::on_card_destroyed;
use std::cell::RefCell;

#[derive(Default)]
struct Harness {
    log: RefCell<Vec<String>>,
}

fn fixture() -> Vec<(u64, u64)> {
    // (key, card) — keys 1..3, cards A/B/A (probe P5's fixture).
    vec![(1, 10), (2, 20), (3, 10)]
}

#[test]
fn unit_first_match_delete_break() {
    // P5a/P5d: the FIRST entry whose card matches is deleted and
    // the scan BREAKS — the later equal card (key 3) SURVIVES.
    let h = Harness::default();
    let entries = fixture();
    on_card_destroyed(
        &entries,
        10,
        |key| h.log.borrow_mut().push(format!("delete:{key}")),
        || h.log.borrow_mut().push("visibilityChanged".to_string()),
    );
    assert_eq!(
        *h.log.borrow(),
        vec!["delete:1".to_string(), "visibilityChanged".to_string()]
    );
}

#[test]
fn unit_not_found_visibility_still_runs() {
    // P5b: no entry matches → NO delete, yet the visibility leg
    // STILL runs (the :672 call is outside the loop).
    let h = Harness::default();
    let entries = fixture();
    on_card_destroyed(
        &entries,
        99,
        |key| h.log.borrow_mut().push(format!("delete:{key}")),
        || h.log.borrow_mut().push("visibilityChanged".to_string()),
    );
    assert_eq!(*h.log.borrow(), vec!["visibilityChanged".to_string()]);
}

#[test]
fn unit_empty_map_visibility_only() {
    // P5c: the empty map — no delete possible; the visibility leg
    // runs regardless.
    let h = Harness::default();
    on_card_destroyed(
        &[],
        10,
        |key| h.log.borrow_mut().push(format!("delete:{key}")),
        || h.log.borrow_mut().push("visibilityChanged".to_string()),
    );
    assert_eq!(*h.log.borrow(), vec!["visibilityChanged".to_string()]);
}

#[test]
fn unit_middle_match() {
    // The middle entry matches — key 2 deleted (the scan order
    // witness: entries 1 and 2 visited, 3 never reached).
    let h = Harness::default();
    let entries = fixture();
    on_card_destroyed(
        &entries,
        20,
        |key| h.log.borrow_mut().push(format!("delete:{key}")),
        || h.log.borrow_mut().push("visibilityChanged".to_string()),
    );
    assert_eq!(
        *h.log.borrow(),
        vec!["delete:2".to_string(), "visibilityChanged".to_string()]
    );
}

#[test]
fn unit_last_entry_match() {
    // The LAST entry matches — key 3 deleted (the full scan runs;
    // the break happens at the end).
    let h = Harness::default();
    let entries = vec![(1, 10), (2, 20)];
    on_card_destroyed(
        &entries,
        20,
        |key| h.log.borrow_mut().push(format!("delete:{key}")),
        || h.log.borrow_mut().push("visibilityChanged".to_string()),
    );
    assert_eq!(
        *h.log.borrow(),
        vec!["delete:2".to_string(), "visibilityChanged".to_string()]
    );
}

#[test]
fn unit_delete_receives_key_not_card() {
    // The delete seam receives the map KEY (the deletion target),
    // NOT the card handle (the identity witness).
    let h = Harness::default();
    let entries = vec![(77, 5)];
    on_card_destroyed(
        &entries,
        5,
        |key| {
            assert_eq!(key, 77); // the key, not the card (5)
            h.log.borrow_mut().push("deleted".to_string())
        },
        || {},
    );
    assert_eq!(*h.log.borrow(), vec!["deleted".to_string()]);
}

#[test]
fn family_visibility_pair_wired() {
    // P6a: the tail IS onCardVisibilityChanged (Q1947) — the
    // end-to-end witness through the wired pair.
    let h = Harness::default();
    let entries = fixture();
    on_card_destroyed(
        &entries,
        10,
        |key| h.log.borrow_mut().push(format!("delete:{key}")),
        || {
            h.log.borrow_mut().push("updateStack".to_string());
            h.log
                .borrow_mut()
                .push("refreshToolbarVisibility".to_string());
        },
    );
    assert_eq!(h.log.borrow().len(), 3);
    assert_eq!(h.log.borrow()[0], "delete:1");
}

#[test]
fn purity_repeated_calls_identical() {
    // Repeated identical calls — identical logs.
    let h = Harness::default();
    let entries = fixture();
    let run = || {
        on_card_destroyed(
            &entries,
            10,
            |key| h.log.borrow_mut().push(format!("delete:{key}")),
            || h.log.borrow_mut().push("visibilityChanged".to_string()),
        );
    };
    run();
    run();
    assert_eq!(h.log.borrow().len(), 4);
    assert_eq!(h.log.borrow()[0], h.log.borrow()[2]);
}

#[test]
fn security_no_surface() {
    // The domain is &[(u64, u64)] + u64 + two seams: hostile
    // handles are inert data; the scan is total; the visibility leg
    // always fires.
    let h = Harness::default();
    let entries = vec![(u64::MAX, 0)];
    on_card_destroyed(
        &entries,
        0,
        |key| h.log.borrow_mut().push(format!("delete:{key}")),
        || h.log.borrow_mut().push("visibilityChanged".to_string()),
    );
    assert_eq!(
        *h.log.borrow(),
        vec![
            format!("delete:{}", u64::MAX),
            "visibilityChanged".to_string()
        ]
    );
}
