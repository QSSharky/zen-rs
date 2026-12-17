// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#toggleOpenWhenDone(download)` — the
// leading-`#` private convention DROPPED (B171) —
// `src/zen/library/ZenLibraryWidget.sys.mjs:346` (Q1479 — size 5):
// `download.launchWhenSucceeded = !download.launchWhenSucceeded;
// download._launchedFromPanel = download.launchWhenSucceeded;
// this.#updateList();` — the FOUR-step order. Citation:
// ZenLibraryWidget.sys.mjs:346 — the queue row Q1479 (own line,
// exact, no range). Pins from probe b206_probe.js P4 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::toggle_open_when_done;
use std::cell::RefCell;

/// The IN-TEST reference — an independent 4-step model.
fn ref_toggle(current: bool, seen: &mut Vec<(&'static str, bool)>) {
    // JS: download.launchWhenSucceeded = !download.launchWhenSucceeded;
    let toggled = !current;
    seen.push(("launch", toggled));
    // JS: download._launchedFromPanel = download.launchWhenSucceeded;
    seen.push(("launched", toggled));
    // JS: this.#updateList();
    seen.push(("update", false));
}

#[test]
fn unit_order_four_steps() {
    // P4 order witness: read → write1 → write2 → update (the JS
    // statement sequence).
    let seen = RefCell::new(Vec::new());
    toggle_open_when_done(
        || false,
        |v| seen.borrow_mut().push(("launch", v)),
        |v| seen.borrow_mut().push(("launched", v)),
        || seen.borrow_mut().push(("update", false)),
    );
    assert_eq!(
        *seen.borrow(),
        vec![("launch", true), ("launched", true), ("update", false)]
    );
}

#[test]
fn unit_negation_of_current() {
    // P4: the written value is the NEGATION of the read (false →
    // true; true → false).
    let write1 = RefCell::new(vec![false, false]);
    toggle_open_when_done(|| false, |v| write1.borrow_mut()[0] = v, |_| (), || ());
    assert!(write1.borrow()[0]);
    let write2 = RefCell::new(vec![true, true]);
    toggle_open_when_done(|| true, |v| write2.borrow_mut()[0] = v, |_| (), || ());
    assert!(!write2.borrow()[0]);
}

#[test]
fn unit_readback_same_value() {
    // P4: the _launchedFromPanel leg receives the SAME negated value
    // as the launchWhenSucceeded leg (the readback of the
    // just-written field).
    let pair = RefCell::new(vec![(false, false)]);
    toggle_open_when_done(
        || false,
        |v| pair.borrow_mut()[0].0 = v,
        |v| pair.borrow_mut()[0].1 = v,
        || (),
    );
    assert_eq!(pair.borrow()[0], (true, true));
    let pair2 = RefCell::new(vec![(true, true)]);
    toggle_open_when_done(
        || true,
        |v| pair2.borrow_mut()[0].0 = v,
        |v| pair2.borrow_mut()[0].1 = v,
        || (),
    );
    assert_eq!(pair2.borrow()[0], (false, false));
}

#[test]
fn unit_update_runs_last() {
    // P4: the updateList leg runs AFTER both writes (witness: at
    // update time both writes already landed).
    let writes = std::cell::Cell::new(0);
    let update_at = std::cell::Cell::new(-1);
    toggle_open_when_done(
        || false,
        |_| writes.set(writes.get() + 1),
        |_| writes.set(writes.get() + 1),
        || update_at.set(writes.get()),
    );
    assert_eq!(update_at.get(), 2);
}

#[test]
fn unit_each_seam_exactly_once() {
    // One call in — one read + two writes + one update (no
    // duplication, no retry).
    let calls = std::cell::Cell::new(0);
    toggle_open_when_done(
        || {
            calls.set(calls.get() + 1);
            false
        },
        |_| calls.set(calls.get() + 1),
        |_| calls.set(calls.get() + 1),
        || calls.set(calls.get() + 1),
    );
    assert_eq!(calls.get(), 4);
}

#[test]
fn unit_security_extreme_no_panic() {
    // Security pin: the port is pure seam orchestration (the
    // download handle is host-resolved) — no panic surface.
    let seen = RefCell::new(Vec::new());
    toggle_open_when_done(
        || true,
        |v| seen.borrow_mut().push(v),
        |v| seen.borrow_mut().push(v),
        || (),
    );
    assert_eq!(seen.borrow().len(), 2);
}

#[test]
fn family_pair_reader_shape() {
    // Family pin: the download-state family — the existing
    // `opens_when_done` port (Q1417) is the pure READER (returns the
    // bool); this port is the TOGGLER (writes the negation + the
    // companion field + the update) — witness: the reader answers,
    // the toggler mutates.
    let state = rewritten_rust::zen::library::DownloadOpenState {
        stopped: false,
        launch_when_succeeded: true,
    };
    let read = rewritten_rust::zen::library::opens_when_done(state);
    // the reader answers the pure predicate (no writes happen):
    assert!(read);
    let seen = RefCell::new(Vec::new());
    toggle_open_when_done(
        || false,
        |v| seen.borrow_mut().push(v),
        |v| seen.borrow_mut().push(v),
        || (),
    );
    assert_eq!(seen.borrow().len(), 2);
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every current value matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let current = i % 2 == 0;
        let mut expect = Vec::new();
        ref_toggle(current, &mut expect);
        let seen = RefCell::new(Vec::new());
        toggle_open_when_done(
            move || current,
            |v| seen.borrow_mut().push(("launch", v)),
            |v| seen.borrow_mut().push(("launched", v)),
            || seen.borrow_mut().push(("update", false)),
        );
        assert_eq!(*seen.borrow(), expect, "case {i}");
    }
}
