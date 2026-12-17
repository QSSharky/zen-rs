// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

// Clean-room unit under test: `isTabGroupLabel(element)` —
// `src/zen/drag-and-drop/ZenDragAndDrop.js:12` (Q1023 — size 12):
// the module-block const arrow, a PURE DELEGATION to the browser's
// own probe. Citation: ZenDragAndDrop.js:12 — the queue row Q1023
// (exact line, no range). Pins from probe b164_probe.js C1–C3,
// P20–P21 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::drag_and_drop::{is_essentials_promo, is_tab_group_label};

/// The forwarded-handle capture — the seam records EVERY element
/// handle it receives, verbatim.
fn capturing_seam(answer: bool, log: &Rc<RefCell<Vec<u64>>>) -> impl FnOnce(u64) -> bool {
    let log = log.clone();
    move |el: u64| {
        log.borrow_mut().push(el);
        answer
    }
}

/// The constant-answer seams (the DOM contract domain).
fn answer_true(_el: u64) -> bool {
    true
}

fn answer_false(_el: u64) -> bool {
    false
}

/// Independent reference model: the delegation as an explicit
/// control-flow encoding — the answer passes through unchanged,
/// the handle is consumed by the seam. Distinct code path from
/// the unit (the `is_moving_tab` test template precedent).
fn reference_delegation(answer: bool) -> bool {
    if answer {
        true
    } else {
        false
    }
}

#[test]
fn unit_passes_the_browser_answer_through() {
    // Observed contract (`ZenDragAndDrop.js:12`): the probe returns
    // `gBrowser.isTabGroupLabel(element)` — the browser's answer
    // goes out UNCHANGED (no coercion).
    assert!(is_tab_group_label(41, answer_true));
    assert!(!is_tab_group_label(41, answer_false));
}

#[test]
fn unit_element_forwarded_verbatim() {
    // The handle reaches the seam EXACTLY as passed — 0, 41 and the
    // u64 extremes all forward untouched (the probe adds no
    // transformation; probe C2 — the JS-side double-number corner
    // lives here as the u64::MAX pin).
    let log: Rc<RefCell<Vec<u64>>> = Rc::new(RefCell::new(Vec::new()));
    is_tab_group_label(0, capturing_seam(true, &log));
    is_tab_group_label(41, capturing_seam(true, &log));
    is_tab_group_label(u64::MAX, capturing_seam(true, &log));
    assert_eq!(*log.borrow(), vec![0u64, 41u64, u64::MAX]);
}

#[test]
fn unit_seam_called_exactly_once() {
    // Exactly ONE delegation per probe call — no retry, no double
    // hop (probe C3).
    let log: Rc<RefCell<Vec<u64>>> = Rc::new(RefCell::new(Vec::new()));
    is_tab_group_label(7, capturing_seam(true, &log));
    assert_eq!(log.borrow().len(), 1);
    is_tab_group_label(7, capturing_seam(false, &log));
    assert_eq!(log.borrow().len(), 2);
}

#[test]
fn edge_answer_domain_is_exhaustive() {
    // The DOM answer domain `{true, false}` (`is_moving_tab`
    // precedent) — both extremes answer themselves.
    let answers: [(fn(u64) -> bool, bool); 2] = [(answer_true, true), (answer_false, false)];
    for (seam, expected) in answers {
        assert_eq!(is_tab_group_label(41, seam), expected);
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Grid over the answer domain × the handle domain: the unit's
    // answer equals the reference encoding in every cell (the
    // handle never influences the answer — pure delegation).
    let handles: [u64; 3] = [0, 41, u64::MAX];
    let probes: [(fn(u64) -> bool, bool); 2] = [(answer_true, true), (answer_false, false)];
    for (seam, answer) in probes {
        for handle in &handles {
            assert_eq!(
                is_tab_group_label(*handle, seam),
                reference_delegation(answer),
                "handle={handle}"
            );
        }
    }
}

#[test]
fn member_selection_pin() {
    // Distinct seams differing in the single injected answer: each
    // answer follows its own seam (never cross-wired, never a
    // fixed value) — the unit reads the seam and nothing else.
    assert!(is_tab_group_label(41, answer_true));
    assert!(!is_tab_group_label(41, answer_false));
    assert!(is_tab_group_label(41, answer_true));
}

#[test]
fn purity_repeated_calls_are_stable() {
    // Purity ×1000: repeated calls over both seams agree; the port
    // holds no state between calls (probe P20).
    for i in 0..1000 {
        let expected = i % 2 == 0;
        let seam = if expected { answer_true } else { answer_false };
        assert_eq!(is_tab_group_label(41, seam), expected);
    }
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`,
    // `javascript:`, `; rm -rf /` — represented as handles (the
    // probe never inspects the handle: only the seam receives it,
    // verbatim). The port itself has NO string surface on its side
    // (the `is_moving_tab` inert-payload precedent).
    let log: Rc<RefCell<Vec<u64>>> = Rc::new(RefCell::new(Vec::new()));
    let payload_handles: [u64; 3] = [0xDEADBEEF, 0x534352495054, 0x726D2072662F];
    for h in &payload_handles {
        assert!(is_tab_group_label(*h, capturing_seam(true, &log)));
    }
    // every payload forwarded verbatim; nothing else happened.
    assert_eq!(*log.borrow(), payload_handles);
}

#[test]
fn family_pin_independence_from_sibling_probe() {
    // The sibling const-block probe `isEssentialsPromo`
    // (`ZenDragAndDrop.js:13` — imported BY NAME ONLY; the queue
    // row Q1024 citation lives in its own test binary): the two
    // probes share NO state — an adversarial interleaving never
    // cross-wires a delegation answer into the tag probe or back
    // (probe P21).
    let seq: Vec<bool> = (0..10)
        .flat_map(|i| {
            [
                is_tab_group_label(i, answer_true),
                is_essentials_promo(Some(1), |_el| "DIV".to_string()),
            ]
        })
        .collect();
    let expected: Vec<bool> = (0..20).map(|i| i % 2 == 0).collect();
    assert_eq!(seq, expected);
}
