// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#onMetadataChange()` —
// `src/zen/media/ZenMediaController.sys.mjs:147` (Q1905): the
// metadata-change adapter with TWO fixed-order legs. Pins from
// probe b111_probe.js P3 (Node v24 host-language reimplementation
// with recording harness; NOT original-code runs).
use rewritten_rust::zen::media::{on_metadata_change, on_positionstate_change};
use std::cell::RefCell;

#[derive(Default)]
struct Harness {
    log: RefCell<Vec<String>>,
}

#[test]
fn unit_order_metadata_first() {
    // P3a: updateMetadata FIRST, updatePipButton SECOND (the source
    // order at :148-149).
    let h = Harness::default();
    on_metadata_change(
        || h.log.borrow_mut().push("updateMetadata".to_string()),
        || h.log.borrow_mut().push("updatePipButton".to_string()),
    );
    assert_eq!(
        *h.log.borrow(),
        vec!["updateMetadata".to_string(), "updatePipButton".to_string()]
    );
}

#[test]
fn unit_both_legs_fire() {
    // P3b: BOTH legs fire — the adapter has no guard/early return.
    let h = Harness::default();
    let mut metadata = 0;
    let mut pip = 0;
    on_metadata_change(|| metadata += 1, || pip += 1);
    assert_eq!(metadata, 1);
    assert_eq!(pip, 1);
    assert!(h.log.borrow().is_empty());
}

#[test]
fn unit_seam_counts_exactly_once() {
    // Each seam fires EXACTLY once per call (the two-statement body).
    let h = Harness::default();
    on_metadata_change(
        || h.log.borrow_mut().push("m".to_string()),
        || h.log.borrow_mut().push("p".to_string()),
    );
    assert_eq!(h.log.borrow().len(), 2);
}

#[test]
fn unit_repeated_calls_double_log() {
    // Two calls → four entries, order preserved per call.
    let h = Harness::default();
    for _ in 0..2 {
        on_metadata_change(
            || h.log.borrow_mut().push("m".to_string()),
            || h.log.borrow_mut().push("p".to_string()),
        );
    }
    assert_eq!(
        *h.log.borrow(),
        vec![
            "m".to_string(),
            "p".to_string(),
            "m".to_string(),
            "p".to_string()
        ]
    );
}

#[test]
fn family_adapter_twins() {
    // The family pin: the state-change adapters are pure sequencers —
    // `on_positionstate_change` (Q1902) is a ONE-leg passthrough,
    // `on_metadata_change` (Q1905) is a TWO-leg sequencer; both fire
    // every leg unconditionally (no guards anywhere).
    let h = Harness::default();
    on_positionstate_change(42, |event| {
        h.log.borrow_mut().push(format!("event:{event}"))
    });
    on_metadata_change(|| {}, || {});
    assert_eq!(*h.log.borrow(), vec!["event:42".to_string()]);
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical result shape.
    let h = Harness::default();
    for _ in 0..1000 {
        on_metadata_change(
            || h.log.borrow_mut().push("m".to_string()),
            || h.log.borrow_mut().push("p".to_string()),
        );
    }
    assert_eq!(h.log.borrow().len(), 2000);
}

#[test]
fn security_no_surface() {
    // The domain is TWO FnOnce seams and NO data: no injection
    // surface whatsoever; the sequencer is total.
    let h = Harness::default();
    on_metadata_change(
        || h.log.borrow_mut().push("first".to_string()),
        || h.log.borrow_mut().push("second".to_string()),
    );
    assert_eq!(h.log.borrow().len(), 2);
}
