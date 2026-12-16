// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `updateHighlight` —
// `src/zen/boosts/ZenSelectorComponent.sys.mjs:250` (Q0583): the
// rebuild sequence removeHighlight() → showHighlight(getSelection())
// (the JS argument evaluation: getSelection() completes BEFORE the
// showHighlight call). Probe pins (/tmp/opencode/b100_probe.js T1–T8;
// Node v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::update_highlight;
use std::cell::Cell;
use std::cell::RefCell;

/// The recording-seam harness (the T1/T2/T5 witness): the call order
/// plus the selection value the show seam received.
#[derive(Default)]
struct Recorder {
    order: RefCell<String>,
    seen: RefCell<Option<String>>,
}

impl Recorder {
    fn note(&self, step: &str) {
        self.order.borrow_mut().push_str(step);
    }
}

#[test]
fn unit_sequence_and_identity_passthrough() {
    // Probe T1: the order remove→get→show; the show seam receives the
    // EXACT value the get seam produced (identity — a String stand-in
    // for the element list; the generic <S> fabricates nothing).
    let rec = Recorder::default();
    let selection = String::from("elem-list");
    update_highlight(
        || rec.note("remove"),
        || {
            rec.note("get");
            selection.clone()
        },
        |sel| {
            rec.note("show");
            *rec.seen.borrow_mut() = Some(sel);
        },
    );
    assert_eq!(rec.order.borrow().as_str(), "removegetshow");
    assert_eq!(rec.seen.borrow().as_deref(), Some("elem-list"));
}

#[test]
fn unit_get_evaluates_before_show() {
    // Probe T2: the JS argument evaluation — getSelection() completes
    // BEFORE the showHighlight call (the index witness: remove=0,
    // get=1, show=2 — a swapped order would fail the compare).
    let seen_idx = RefCell::new([0u64; 3]);
    let indices = Cell::new(0u64);
    update_highlight(
        || {
            seen_idx.borrow_mut()[0] = indices.get();
            indices.set(indices.get() + 1);
        },
        || {
            seen_idx.borrow_mut()[1] = indices.get();
            indices.set(indices.get() + 1);
            "x"
        },
        |_s| {
            seen_idx.borrow_mut()[2] = indices.get();
        },
    );
    assert_eq!(*seen_idx.borrow(), [0, 1, 2]);
}

#[test]
fn unit_get_called_exactly_once_per_call() {
    // Probe T3: the get seam fires EXACTLY once per update_highlight
    // (no duplicate getSelection); a second update_highlight runs the
    // whole sequence again (fresh calls — no caching).
    let gets = Cell::new(0usize);
    let shows = Cell::new(0usize);
    for _ in 0..2 {
        update_highlight(
            || {},
            || {
                gets.set(gets.get() + 1);
                "e"
            },
            |_s| shows.set(shows.get() + 1),
        );
    }
    assert_eq!(gets.get(), 2);
    assert_eq!(shows.get(), 2);
}

#[test]
fn edge_empty_selection_flows_unfiltered() {
    // Probe T4: the empty selection (Vec stand-in) flows UNFILTERED —
    // update_highlight has NO length logic (the 100-cap lives in
    // showHighlight, the queued Q0584 method — caller-side).
    let rec = Recorder::default();
    update_highlight(
        || rec.note("remove"),
        || {
            rec.note("get");
            Vec::<i32>::new()
        },
        |sel| {
            rec.note("show");
            *rec.seen.borrow_mut() = Some(format!("{}", sel.len()));
        },
    );
    assert_eq!(rec.order.borrow().as_str(), "removegetshow");
    assert_eq!(rec.seen.borrow().as_deref(), Some("0"));
}

#[test]
fn purity_repeated_calls_identical_sequences() {
    // Probe T5: three repeated runs produce identical sequences (the
    // unit is stateless; the seams carry all state).
    for _ in 0..3 {
        let rec = Recorder::default();
        update_highlight(
            || rec.note("remove"),
            || {
                rec.note("get");
                "e"
            },
            |_s| rec.note("show"),
        );
        assert_eq!(rec.order.borrow().as_str(), "removegetshow");
    }
}

#[test]
fn edge_unit_carrier_flows() {
    // Probe T6: the unit carrier () flows (the JS undefined stand-in —
    // no special empty handling in update_highlight).
    let fired = Cell::new(false);
    update_highlight(|| {}, || (), |()| fired.set(true));
    assert!(fired.get());
}

#[test]
fn security_thousand_calls_total() {
    // Probe T7: 1000 repeated calls — total, no crash, every call
    // completes the sequence (the counter witness).
    let calls = Cell::new(0usize);
    for _ in 0..1000 {
        update_highlight(
            || calls.set(calls.get() + 1),
            || "e",
            |_s| calls.set(calls.get() + 1),
        );
    }
    assert_eq!(calls.get(), 2000);
}

#[test]
fn behavioral_members_never_observed() {
    // Probe T8: the selection members are NOT observed — the show seam
    // receives the carrier untouched (the stand-in is a structured
    // value; the port forwards it byte-for-byte, no member access).
    let received: RefCell<Option<Vec<String>>> = RefCell::new(None);
    let payload: Vec<String> = vec!["a".to_string(), "b".to_string()];
    update_highlight(
        || {},
        || payload.clone(),
        |sel| *received.borrow_mut() = Some(sel),
    );
    let got = received.borrow();
    assert_eq!(got.as_deref().map(|v| v.len()), Some(2));
    assert_eq!(got.as_deref(), Some(payload.as_slice()));
}
