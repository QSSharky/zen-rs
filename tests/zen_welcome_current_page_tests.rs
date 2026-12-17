// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get currentPage()` —
// `src/zen/welcome/ZenWelcome.mjs:262` (Q3151): the current-page
// getter (the ONE-expression lookup `this.pages[this.index]` —
// the JS array semantics: NEVER panics; out-of-range AND
// negative index both yield None). Family import: next (Q3154 —
// the composition consumer; the B128 family-pair scheme).
// Pins from probe b138_probe.js P1/P5/P6/P7 (Node v24
// host-language reimplementation; NOT original-code runs).
// Citation: ZenWelcome.mjs:262 — the queue row Q3151 (exact
// line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::welcome::{current_page, next};

/// Independent reference (ZenSelectorComponent-free formulation —
/// the range-check reading of the JS array lookup):
/// `pages[index]` is defined ONLY for 0 <= index < len; every
/// other index (beyond OR negative — a plain property lookup) is
/// undefined = None.
fn reference(pages: &[u64], index: i32) -> Option<u64> {
    if index >= 0 && (index as usize) < pages.len() {
        Some(pages[index as usize])
    } else {
        None
    }
}

#[test]
fn unit_hit() {
    // P1a: the in-range index resolves the handle.
    assert_eq!(current_page(&[10, 11, 12], 1), Some(11));
}

#[test]
fn unit_out_of_range_none() {
    // P1b: beyond the end — undefined = None (NO panic).
    assert_eq!(current_page(&[10, 11, 12], 5), None);
}

#[test]
fn unit_negative_none() {
    // P1c: the NEGATIVE index — a JS array property lookup is
    // undefined (the port mirrors: None, NOT a panic/index-wrap).
    assert_eq!(current_page(&[10, 11, 12], -1), None);
}

#[test]
fn unit_empty_pages_none() {
    // P1d: empty pages — every index is out of range.
    assert_eq!(current_page(&[], 0), None);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The pages × index matrix against the independent
    // range-check reference.
    let page_sets: Vec<Vec<u64>> = vec![vec![], vec![42], vec![10, 11, 12]];
    for pages in page_sets {
        for index in [-3_i32, -1, 0, 1, 2, 3, 1000] {
            assert_eq!(
                current_page(&pages, index),
                reference(&pages, index),
                "pages={pages:?} index={index}"
            );
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P5: 1000 calls — the identical result each time.
    for i in 0..1000 {
        assert_eq!(current_page(&[10, 11, 12], 1), Some(11), "i={i}");
        assert_eq!(current_page(&[10, 11, 12], 9), None, "i={i}");
    }
}

#[test]
fn security_handles_travel_as_data() {
    // P6a: the page handles are OPAQUE (u64) — they travel
    // verbatim through the lookup; the port never fabricates or
    // rewrites them (the index is the ONLY arithmetic domain).
    assert_eq!(current_page(&[u64::MAX, 7], 0), Some(u64::MAX));
    assert_eq!(current_page(&[u64::MAX], 0), Some(u64::MAX));
}

#[test]
fn family_link_next_composition() {
    // P7b: next() resolves the page via the SAME semantics — the
    // port composes current_page internally (the JS getter
    // reuse `this.currentPage`). The commit seam receives
    // EXACTLY the page current_page resolves.
    let pages = [10_u64, 11];
    let resolved = current_page(&pages, 0);
    let log = Rc::new(RefCell::new(Vec::new()));
    let log_rec = Rc::clone(&log);
    next(
        &pages,
        0,
        77,
        Some(&move |page, content| {
            log_rec
                .borrow_mut()
                .push(format!("commit:{page}:{content}"));
        }),
        move |index, direction| {
            // show — the flow continues (not pinned here).
            let _ = (index, direction);
        },
    );
    assert_eq!(resolved, Some(10));
    assert_eq!(log.borrow().clone(), vec!["commit:10:77"]);
    // The absent-page case: the commit NEVER fires (P3b) while
    // current_page agrees (None).
    assert_eq!(current_page(&pages, 5), None);
}
