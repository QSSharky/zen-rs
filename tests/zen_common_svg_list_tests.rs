// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

// Clean-room unit under test: `get svgList()` —
// `src/zen/common/emojis/ZenEmojiPicker.mjs:106` (Q0714 — size 3):
// the zero-input element lookup with the «svgs» PLURAL literal.
// Citation: ZenEmojiPicker.mjs:106 — the queue row Q0714 (exact
// line, no range). Pins from probe b168_probe.js L2/L4/L5, P-1
// (Node v24 host-language reimplementation; NOT original-code runs).
// Siblings (name-only): `emoji_list` (Q0713), `search_input` (Q0715).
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
/// «svgs» PLURAL suffix — the L4 pairwise-distinct pin of the
/// family: NOT «svg», NOT «list»).
const SVGS_LITERAL: &str = "PanelUI-zen-emojis-picker-svgs";

/// The IN-TEST reference — the lookup as an explicit call with the
/// literal written out; distinct code path from the unit (the
/// `is_moving_tab` test template precedent).
fn ref_lookup(answer: Option<u64>) -> Option<u64> {
    let doc = |id: &str| {
        if id == "PanelUI-zen-emojis-picker-svgs" {
            answer
        } else {
            None
        }
    };
    doc("PanelUI-zen-emojis-picker-svgs")
}

/// Run the port with a logging seam over the given answer.
fn run_svgs(answer: Option<u64>, log: &Log) -> Option<u64> {
    let l = log.clone();
    svg_list(move |id| {
        rec(&l, &format!("doc:getElementById({id})"));
        answer
    })
}

#[test]
fn unit_literal_verbatim() {
    // L2: the seam receives EXACTLY «PanelUI-zen-emojis-picker-svgs»
    // — the PLURAL «svgs» suffix VERBATIM (a «svg» singular port
    // would fail this pin).
    let log = new_log();
    run_svgs(Some(41), &log);
    assert_eq!(
        log.borrow().clone(),
        vec![format!("doc:getElementById({SVGS_LITERAL})")]
    );
}

#[test]
fn unit_seam_called_exactly_once() {
    // L7: ONE port call → EXACTLY ONE seam invocation (no caching,
    // no dedup across calls).
    let log = new_log();
    run_svgs(Some(41), &log);
    run_svgs(Some(41), &log);
    assert_eq!(log.borrow().len(), 2);
}

#[test]
fn unit_answer_passes_verbatim() {
    // L5: the PRESENT answer wins VERBATIM — 99, the falsy 0 and
    // the u64 extreme pass through untouched (no guard applies).
    let log = new_log();
    assert_eq!(run_svgs(Some(99), &log), Some(99));
    assert_eq!(run_svgs(Some(0), &log), Some(0));
    assert_eq!(run_svgs(Some(u64::MAX), &log), Some(u64::MAX));
}

#[test]
fn unit_absent_answer_never_fabricated() {
    // L6: the ABSENT element (None — JS null) returns VERBATIM —
    // the port NEVER fabricates a handle in its place.
    let log = new_log();
    assert_eq!(run_svgs(None, &log), None);
    assert_eq!(log.borrow().len(), 1, "the absent path still hops once");
}

#[test]
fn unit_zero_input_surface() {
    // L7 — SECURITY: the getter has NO input surface — the seam
    // receives the literal and NOTHING else. Inert payloads are
    // INCONCEIVABLE as inputs here; the pin: the seam's world is
    // the single literal string.
    let log = new_log();
    run_svgs(Some(41), &log);
    let tags = log.borrow().clone();
    assert_eq!(tags.len(), 1);
    assert_eq!(tags[0], format!("doc:getElementById({SVGS_LITERAL})"));
}

#[test]
fn unit_family_literals_pairwise_distinct() {
    // L4 — the THREE family literals are pairwise DISTINCT: each
    // sibling getter fires its OWN suffix (the adversarial
    // interleaving never borrows a neighbour's literal).
    let log = new_log();
    let (l1, l2, l3) = (log.clone(), log.clone(), log.clone());
    svg_list(move |id| {
        rec(&l1, id);
        None
    });
    emoji_list(move |id| {
        rec(&l2, id);
        None
    });
    search_input(move |id| {
        rec(&l3, id);
        None
    });
    let tags = log.borrow().clone();
    assert_eq!(tags[0], SVGS_LITERAL);
    assert_eq!(tags[1], "PanelUI-zen-emojis-picker-list");
    assert_eq!(tags[2], "PanelUI-zen-emojis-picker-search");
    // the svgs literal appears EXACTLY once — never borrowed:
    assert_eq!(tags.iter().filter(|t| *t == SVGS_LITERAL).count(), 1);
}

#[test]
fn unit_matrix_port_vs_reference() {
    // The MATRIX — 4 answers × the reference: the port equals the
    // IN-TEST reference on EVERY cell.
    let answers: [Option<u64>; 4] = [Some(41), Some(0), Some(u64::MAX), None];
    for &answer in &answers {
        let log = new_log();
        let got = run_svgs(answer, &log);
        assert_eq!(got, ref_lookup(answer), "answer={answer:?}");
    }
}

#[test]
fn unit_purity_x1000() {
    // P-1: 1000 calls — EXACTLY one seam hit per call, always with
    // the SAME plural literal (stateless; no drift).
    let log = new_log();
    for i in 0..1000 {
        let l = log.clone();
        svg_list(move |id| {
            rec(&l, id);
            Some(41)
        });
        assert_eq!(log.borrow().len(), i + 1);
        assert_eq!(log.borrow()[i], SVGS_LITERAL);
    }
}

#[test]
fn unit_family_independence_from_sibling_ports() {
    // The siblings `emojiList` (ZenEmojiPicker.mjs:102 — Q0713) and
    // `searchInput` (ZenEmojiPicker.mjs:110 — Q0715): the three
    // getters share NO state — an adversarial interleaving never
    // cross-wires (probe P-2 shape).
    let log = new_log();
    let l1 = log.clone();
    search_input(move |id| {
        rec(&l1, id);
        None
    });
    let l2 = log.clone();
    svg_list(move |id| {
        rec(&l2, id);
        None
    });
    let l3 = log.clone();
    svg_list(move |id| {
        rec(&l3, id);
        None
    });
    assert_eq!(
        log.borrow().clone(),
        vec![
            "PanelUI-zen-emojis-picker-search".to_string(),
            SVGS_LITERAL.to_string(),
            SVGS_LITERAL.to_string(),
        ]
    );
}
