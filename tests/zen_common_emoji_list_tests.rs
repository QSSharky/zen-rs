// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

// Clean-room unit under test: `get emojiList()` —
// `src/zen/common/emojis/ZenEmojiPicker.mjs:102` (Q0713 — size 3):
// the zero-input element lookup with the port-owned literal.
// Citation: ZenEmojiPicker.mjs:102 — the queue row Q0713 (exact
// line, no range). Pins from probe b168_probe.js L1/L5/L6, P-1
// (Node v24 host-language reimplementation; NOT original-code runs).
// Siblings (name-only): `svg_list` (Q0714), `search_input` (Q0715).
use rewritten_rust::zen::common::emoji_ops::{emoji_list, search_input, svg_list};

/// The shared operation log — every seam call appends its tag; the
/// GLOBAL order is the pin (the probe SEQ model).
type Log = Rc<RefCell<Vec<String>>>;

fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

fn rec(log: &Log, tag: &str) {
    log.borrow_mut().push(tag.to_string());
}

/// The PORT-OWNED literal under test — pinned EXACTLY here (the
/// «list» suffix; the siblings carry their own distinct suffixes).
const LIST_LITERAL: &str = "PanelUI-zen-emojis-picker-list";

/// The IN-TEST reference — the lookup as an explicit call with the
/// literal written out; distinct code path from the unit (the
/// `is_moving_tab` test template precedent).
fn ref_lookup(answer: Option<u64>) -> Option<u64> {
    let doc = |id: &str| {
        if id == "PanelUI-zen-emojis-picker-list" {
            answer
        } else {
            None
        }
    };
    doc("PanelUI-zen-emojis-picker-list")
}

/// Run the port with a logging seam over the given answer.
fn run_list(answer: Option<u64>, log: &Log) -> Option<u64> {
    let l = log.clone();
    emoji_list(move |id| {
        rec(&l, &format!("doc:getElementById({id})"));
        answer
    })
}

#[test]
fn unit_literal_verbatim() {
    // L1: the seam receives EXACTLY «PanelUI-zen-emojis-picker-list»
    // — the port-owned VERBATIM literal (the «list» suffix; no
    // typo, no drift).
    let log = new_log();
    run_list(Some(41), &log);
    assert_eq!(
        log.borrow().clone(),
        vec![format!("doc:getElementById({LIST_LITERAL})")]
    );
}

#[test]
fn unit_seam_called_exactly_once() {
    // L7: ONE port call → EXACTLY ONE seam invocation (the getter
    // holds no state and caches nothing).
    let log = new_log();
    run_list(Some(41), &log);
    run_list(Some(41), &log);
    assert_eq!(log.borrow().len(), 2);
}

#[test]
fn unit_answer_passes_verbatim() {
    // L5: the seam's PRESENT answer wins VERBATIM — 99, the falsy
    // but present 0 and the u64 extreme all pass through untouched
    // (the getter applies no guard, no transformation).
    let log = new_log();
    assert_eq!(run_list(Some(99), &log), Some(99));
    assert_eq!(run_list(Some(0), &log), Some(0));
    assert_eq!(run_list(Some(u64::MAX), &log), Some(u64::MAX));
}

#[test]
fn unit_absent_answer_never_fabricated() {
    // L6: the ABSENT element (None — JS null) returns VERBATIM —
    // the port NEVER fabricates an element handle in its place.
    let log = new_log();
    assert_eq!(run_list(None, &log), None);
    assert_eq!(log.borrow().len(), 1, "the absent path still hops once");
}

#[test]
fn unit_zero_input_surface() {
    // L7 — SECURITY: the getter has NO input surface — the seam
    // receives the literal and NOTHING else (no element handle, no
    // payload). Inert payloads are INCONCEIVABLE as inputs here;
    // the pin: the seam's world is the single literal string.
    let log = new_log();
    run_list(Some(41), &log);
    let tags = log.borrow().clone();
    assert_eq!(tags.len(), 1);
    assert_eq!(tags[0], format!("doc:getElementById({LIST_LITERAL})"));
    // (no second token, no handle, no payload ever reaches the
    // seam side — the tag is EXACTLY the literal call.)
}

#[test]
fn unit_matrix_port_vs_reference() {
    // The MATRIX — 4 answers × the reference: the port equals the
    // IN-TEST reference on EVERY cell (the literal dispatches the
    // same way on both sides).
    let answers: [Option<u64>; 4] = [Some(41), Some(0), Some(u64::MAX), None];
    for &answer in &answers {
        let log = new_log();
        let got = run_list(answer, &log);
        assert_eq!(got, ref_lookup(answer), "answer={answer:?}");
    }
}

#[test]
fn unit_purity_x1000() {
    // P-1: 1000 calls — the counter increments EXACTLY once per
    // call, always with the SAME literal (the port is stateless
    // and the literal never drifts).
    let log = new_log();
    for i in 0..1000 {
        let l = log.clone();
        emoji_list(move |id| {
            rec(&l, id);
            Some(41)
        });
        assert_eq!(log.borrow().len(), i + 1);
        assert_eq!(log.borrow()[i], LIST_LITERAL);
    }
}

#[test]
fn unit_family_independence_from_sibling_ports() {
    // The siblings `svgList` (ZenEmojiPicker.mjs:106 — Q0714) and
    // `searchInput` (ZenEmojiPicker.mjs:110 — Q0715): the three
    // getters share NO state — an adversarial interleaving never
    // cross-wires the literals (probe P-2).
    let log = new_log();
    let (l1, l2, l3) = (log.clone(), log.clone(), log.clone());
    emoji_list(move |id| {
        rec(&l1, id);
        None
    });
    search_input(move |id| {
        rec(&l2, id);
        None
    });
    svg_list(move |id| {
        rec(&l3, id);
        None
    });
    let l4 = log.clone();
    emoji_list(move |id| {
        rec(&l4, id);
        None
    });
    assert_eq!(
        log.borrow().clone(),
        vec![
            LIST_LITERAL.to_string(),
            "PanelUI-zen-emojis-picker-search".to_string(),
            "PanelUI-zen-emojis-picker-svgs".to_string(),
            LIST_LITERAL.to_string(),
        ]
    );
}
