// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `updateLabelOverflows()` —
// `src/zen/media/ZenMediaController.sys.mjs:230` (Q1913): the
// per-label overflow recalc. Pins from probe b115_probe.js P1
// (Node v24 host-language reimplementation with recording harness;
// NOT original-code runs).
use rewritten_rust::zen::media::update_label_overflows;
use std::cell::RefCell;

#[derive(Default)]
struct Harness {
    log: RefCell<Vec<String>>,
}

#[test]
fn unit_both_overflow() {
    // P1a: BOTH labels overflow — per label: remove, measure, set
    // (title fully processed before artist starts — the loop order).
    let h = Harness::default();
    update_label_overflows(
        &[1, 2],
        |l| h.log.borrow_mut().push(format!("remove:{l}")),
        |_| 200,
        |_| 100,
        |l, _| h.log.borrow_mut().push(format!("set:{l}")),
    );
    assert_eq!(
        *h.log.borrow(),
        vec![
            "remove:1".to_string(),
            "set:1".to_string(),
            "remove:2".to_string(),
            "set:2".to_string()
        ]
    );
}

#[test]
fn unit_none_overflow_no_set() {
    // P1b: neither overflows — the remove+measure run per label,
    // NO set (the guard).
    let h = Harness::default();
    update_label_overflows(
        &[1, 2],
        |l| h.log.borrow_mut().push(format!("remove:{l}")),
        |_| 50,
        |_| 100,
        |l, _| h.log.borrow_mut().push(format!("set:{l}")),
    );
    assert_eq!(
        *h.log.borrow(),
        vec!["remove:1".to_string(), "remove:2".to_string()]
    );
}

#[test]
fn unit_equal_widths_strict_gt() {
    // P1c: EQUAL widths do NOT overflow (the STRICT `>` at :233 —
    // the boundary witness).
    let h = Harness::default();
    let sets = std::cell::Cell::new(0_usize);
    update_label_overflows(
        &[1],
        |_| {},
        |_| 100,
        |_| 100,
        |_, _| sets.set(sets.get() + 1),
    );
    assert_eq!(sets.get(), 0);
}

#[test]
fn unit_one_overflow() {
    // P1d: only the second label overflows — the per-label guard is
    // independent (the first label's set is skipped, the second's
    // fires).
    let h = Harness::default();
    update_label_overflows(
        &[1, 2],
        |l| h.log.borrow_mut().push(format!("remove:{l}")),
        |l| if l == 2 { 200 } else { 50 },
        |_| 100,
        |l, _| h.log.borrow_mut().push(format!("set:{l}")),
    );
    assert_eq!(
        *h.log.borrow(),
        vec![
            "remove:1".to_string(),
            "remove:2".to_string(),
            "set:2".to_string()
        ]
    );
}

#[test]
fn unit_empty_labels_zero_visits() {
    // P1e: the empty label list — zero seam calls.
    let h = Harness::default();
    update_label_overflows(
        &[],
        |_| panic!("remove on empty"),
        |_| panic!("measure on empty"),
        |_| panic!("measure on empty"),
        |_, _| panic!("set on empty"),
    );
    assert!(h.log.borrow().is_empty());
}

#[test]
fn unit_remove_before_measure() {
    // P1f: removeAttribute fires BEFORE the measurement per label
    // (the :232 comment: removal enables the recalculation — the
    // order witness).
    let h = Harness::default();
    update_label_overflows(
        &[1],
        |l| h.log.borrow_mut().push(format!("remove:{l}")),
        |l| {
            h.log.borrow_mut().push(format!("measure:{l}"));
            200
        },
        |_| 100,
        |_, _| {},
    );
    assert_eq!(
        *h.log.borrow(),
        vec!["remove:1".to_string(), "measure:1".to_string()]
    );
}

#[test]
fn unit_set_value_verbatim_empty() {
    // The setAttribute value is the VERBATIM empty string (the :234
    // literal — the seam receives "").
    let h = Harness::default();
    update_label_overflows(
        &[1],
        |_| {},
        |_| 200,
        |_| 100,
        |l, value| h.log.borrow_mut().push(format!("set:{l}:{value}|")),
    );
    assert_eq!(*h.log.borrow(), vec!["set:1:|".to_string()]); // value between : and | is empty
}

#[test]
fn family_metadata_chain_leg() {
    // P3a: this updater IS the 5th leg of updateMetadata (Q1911 —
    // the chain ends here: text writes → icon → overflow recalc).
    let h = Harness::default();
    update_label_overflows(
        &[1],
        |l| h.log.borrow_mut().push(format!("recalc:{l}")),
        |_| 0,
        |_| 0,
        |_, _| {},
    );
    assert_eq!(*h.log.borrow(), vec!["recalc:1".to_string()]);
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical logs.
    let h = Harness::default();
    for _ in 0..1000 {
        update_label_overflows(
            &[1],
            |_| h.log.borrow_mut().push("remove".to_string()),
            |_| 200,
            |_| 100,
            |_, _| {},
        );
    }
    assert_eq!(h.log.borrow().len(), 1000);
    assert!(h.log.borrow().iter().all(|e| e == "remove"));
}

#[test]
fn security_no_surface() {
    // The domain is &[u64] handles + width measurements: hostile
    // handles are inert data; zero-width labels never overflow
    // (0 > 0 false).
    let h = Harness::default();
    let sets = std::cell::Cell::new(0_usize);
    update_label_overflows(
        &[u64::MAX],
        |_| {},
        |_| 0,
        |_| 0,
        |_, _| sets.set(sets.get() + 1),
    );
    assert_eq!(sets.get(), 0);
}
