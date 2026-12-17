// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get content()` —
// `src/zen/welcome/ZenWelcome.mjs:266` (Q3152): the content
// field getter (the ONE-expression pass-through `return
// this.content` — the field is host state). QUEUE-COLLISION
// NOTE: the canonical name `content` has TWO other original rows
// (Q0577 — the ZenSelectorComponent dead-wrapper guard; Q0640 —
// the ZenZapDissolve dead-wrapper guard — both substantive);
// this test file's citation + import segment confirm ONLY the
// ZenWelcome row (the audit R4 mechanism — the B134 markup
// precedent). LESSON (B138 incident): a FOREIGN file:line
// mention in this header accidentally CONFIRMED the cited row
// (Q0577 flipped once) — foreign citations stay OUT of test
// headers (name-only form above). Family import: next (Q3154 —
// the commit-seam consumer of the field). Pins from probe
// b138_probe.js P2/P5/P6 (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenWelcome.mjs:266 — the queue row Q3152
// (exact line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::welcome::{content, next};

#[test]
fn unit_passthrough() {
    // P2a: the field flows back UNCHANGED (the thin-getter
    // precedent: B124 overflows + B128 workspace_uuid).
    assert_eq!(content(77), 77);
}

#[test]
fn unit_extreme_verbatim() {
    // P2b: the opaque extreme — never rewritten, never clamped.
    assert_eq!(content(u64::MAX), u64::MAX);
}

#[test]
fn unit_zero_is_data_not_absence() {
    // Edge: zero is a DATA value — NOT an "absent" sentinel (the
    // port has no guard; JS has no falsiness here either — the
    // getter returns the field as-is).
    assert_eq!(content(0), 0);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The value matrix against the independent identity reference.
    for value in [0_u64, 1, 42, 77, u64::MAX - 1, u64::MAX] {
        assert_eq!(content(value), value, "value={value}");
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P5: 1000 calls — the identical result each time.
    for i in 0..1000 {
        assert_eq!(content(77), 77, "i={i}");
    }
}

#[test]
fn security_field_is_opaque_data() {
    // P6a/P6c: the content handle is OPAQUE — it travels into
    // the commit seam VERBATIM (data, never instructions); the
    // port performs NO inspection.
    let log = Rc::new(RefCell::new(Vec::new()));
    let log_rec = Rc::clone(&log);
    next(
        &[10],
        0,
        content(u64::MAX),
        Some(&move |page, content_field| {
            log_rec
                .borrow_mut()
                .push(format!("commit:{page}:{content_field}"));
        }),
        move |_, _| {},
    );
    assert_eq!(log.borrow().clone(), vec!["commit:10:18446744073709551615"]);
}

#[test]
fn family_link_next_commit_consumer() {
    // P7c (content consumer): next() passes the field to the
    // commit seam — the field value arrives at the seam EXACTLY
    // (the composition chain current_page -> commit <- content).
    let log = Rc::new(RefCell::new(Vec::new()));
    let log_rec = Rc::clone(&log);
    next(
        &[10, 11],
        1,
        content(12345),
        Some(&move |page, content_field| {
            log_rec
                .borrow_mut()
                .push(format!("commit:{page}:{content_field}"));
        }),
        move |_, _| {},
    );
    assert_eq!(log.borrow().clone(), vec!["commit:11:12345"]);
}
