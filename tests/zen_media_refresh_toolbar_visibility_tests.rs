// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#refreshToolbarVisibility()` —
// `src/zen/media/ZenMediaController.sys.mjs:747` (Q1954): the
// toolbar visibility branch. Pins from probe b113_probe.js P5/P6
// (Node v24 host-language reimplementation with recording harness;
// NOT original-code runs).
use rewritten_rust::zen::media::{has_visible_cards, refresh_toolbar_visibility};
use std::cell::RefCell;

#[derive(Default)]
struct Harness {
    log: RefCell<Vec<String>>,
}

#[test]
fn unit_visible_shows() {
    // P5a: visible cards → showMediaControls ONLY.
    let h = Harness::default();
    refresh_toolbar_visibility(
        true,
        || h.log.borrow_mut().push("show".to_string()),
        || panic!("hide with visible cards"),
    );
    assert_eq!(*h.log.borrow(), vec!["show".to_string()]);
}

#[test]
fn unit_none_hides() {
    // P5b: no visible cards → hideMediaControls ONLY.
    let h = Harness::default();
    refresh_toolbar_visibility(
        false,
        || panic!("show with no visible cards"),
        || h.log.borrow_mut().push("hide".to_string()),
    );
    assert_eq!(*h.log.borrow(), vec!["hide".to_string()]);
}

#[test]
fn unit_exactly_one_leg() {
    // P5c: EXACTLY ONE leg fires per call (the if/else shape —
    // never both, never neither).
    for visible in [true, false] {
        let h = Harness::default();
        let mut shows = 0;
        let mut hides = 0;
        refresh_toolbar_visibility(visible, || shows += 1, || hides += 1);
        assert_eq!(shows + hides, 1, "visible={visible}");
        assert_eq!((shows, hides), if visible { (1, 0) } else { (0, 1) });
    }
}

#[test]
fn family_predicate_twin() {
    // P6b: the Q1938 predicate (has_visible_cards) feeds this branch
    // — the same `!is_hidden` shape decides both the boolean and the
    // branch (the end-to-end witness on a 2-card fixture).
    let cards = [1_u64, 2];
    // Card 1 hidden, card 2 visible → predicate true → show.
    let visible = has_visible_cards(&cards, |c| c == 1);
    let h = Harness::default();
    refresh_toolbar_visibility(
        visible,
        || h.log.borrow_mut().push("show".to_string()),
        || h.log.borrow_mut().push("hide".to_string()),
    );
    assert_eq!(*h.log.borrow(), vec!["show".to_string()]);
    // All hidden → predicate false → hide.
    let visible = has_visible_cards(&cards, |_| true);
    refresh_toolbar_visibility(
        visible,
        || h.log.borrow_mut().push("show".to_string()),
        || h.log.borrow_mut().push("hide".to_string()),
    );
    assert_eq!(h.log.borrow().last().map(String::as_str), Some("hide"));
}

#[test]
fn unit_repeated_calls_alternate() {
    // The branch follows the predicate — repeated alternating calls
    // alternate the legs.
    let h = Harness::default();
    for visible in [true, false, true, false] {
        refresh_toolbar_visibility(
            visible,
            || h.log.borrow_mut().push("show".to_string()),
            || h.log.borrow_mut().push("hide".to_string()),
        );
    }
    assert_eq!(
        *h.log.borrow(),
        vec![
            "show".to_string(),
            "hide".to_string(),
            "show".to_string(),
            "hide".to_string()
        ]
    );
}

#[test]
fn family_empty_collection_ends_hide() {
    // The family pin (end-to-end): an EMPTY collection makes
    // has_visible_cards (Q1938) false → this branch ends in
    // hideMediaControls — the toolbar terminus of the
    // onCardVisibilityChanged (Q1947) pair.
    let h = Harness::default();
    let visible = has_visible_cards(&[], |_| true); // vacuous false
    assert!(!visible);
    refresh_toolbar_visibility(
        visible,
        || h.log.borrow_mut().push("show".to_string()),
        || h.log.borrow_mut().push("hide".to_string()),
    );
    assert_eq!(*h.log.borrow(), vec!["hide".to_string()]);
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated identical calls — identical logs.
    let h = Harness::default();
    for _ in 0..1000 {
        refresh_toolbar_visibility(false, || {}, || h.log.borrow_mut().push("hide".to_string()));
    }
    assert_eq!(h.log.borrow().len(), 1000);
    assert!(h.log.borrow().iter().all(|e| e == "hide"));
}

#[test]
fn security_no_surface() {
    // The domain is one bool + two seams: no injection surface; the
    // branch is total (every input picks exactly one leg).
    let h = Harness::default();
    refresh_toolbar_visibility(true, || h.log.borrow_mut().push("show".to_string()), || {});
    assert_eq!(h.log.borrow().len(), 1);
}
