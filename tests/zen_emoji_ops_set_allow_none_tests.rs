// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B370 (2026-12-20): backs queue Q0718 setAllowNone — original
// ZenEmojiPicker.mjs:142-148. Ground truth: probe b370_probe.js
// 20/20 (pins S1-S7). The selectEmoji sibling (Q0724) is
// name-only (the B348 self-citation discipline).
#![forbid(unsafe_code)]

use rewritten_rust::zen::common::emoji_ops::{set_allow_none, EmojiPanel};
use std::cell::Cell;
use std::cell::RefCell;

/// One captured DOM op (attribute + optional value).
type Op = (String, String);

fn run(allow_none: bool) -> (Vec<Op>, Vec<Op>) {
    let removed: RefCell<Vec<Op>> = RefCell::new(Vec::new());
    let set: RefCell<Vec<Op>> = RefCell::new(Vec::new());
    set_allow_none(
        allow_none,
        &EmojiPanel,
        |_panel, attr| removed.borrow_mut().push((attr.to_string(), String::new())),
        |_panel, attr, value| set.borrow_mut().push((attr.to_string(), value.to_string())),
    );
    let removed_out = removed.borrow().clone();
    let set_out = set.borrow().clone();
    (removed_out, set_out)
}

#[test]
fn behavioral_remove_path() {
    // S1 — allow=true: the REMOVE path (:143-145 — VERBATIM
    // «hide-none-option»; the SET leg is NEVER reached — the
    // :145 early return).
    let (removed, set) = run(true);
    assert_eq!(
        removed,
        vec![("hide-none-option".to_string(), String::new())]
    );
    assert!(set.is_empty());
}

#[test]
fn behavioral_set_path() {
    // S2 — allow=false: the SET path (:147 — VERBATIM
    // «hide-none-option» + «true» the VALUE; the REMOVE leg is
    // skipped — the if/else exclusivity).
    let (removed, set) = run(false);
    assert!(removed.is_empty());
    assert_eq!(
        set,
        vec![("hide-none-option".to_string(), "true".to_string())]
    );
}

#[test]
fn edge_exclusivity() {
    // S3 — EXACTLY ONE DOM op per call (the counter across both
    // paths — the if/return vs the tail set :143-147).
    let ops = Cell::new(0u32);
    let count = || ops.set(ops.get() + 1);
    set_allow_none(
        true,
        &EmojiPanel,
        |_panel, _attr| count(),
        |_, _, _| count(),
    );
    set_allow_none(
        false,
        &EmojiPanel,
        |_panel, _attr| count(),
        |_, _, _| count(),
    );
    assert_eq!(ops.get(), 2);
}

#[test]
fn behavioral_seam_fires() {
    // S4 — the panel passthrough witness: the seams FIRE (the
    // opaque EmojiPanel handle is forwarded to the DOM ops —
    // the unit struct is indistinguishable; the forward is
    // witnessed by the call — the AnimatedElement B369
    // limitation, recorded).
    let fired = Cell::new(false);
    set_allow_none(
        true,
        &EmojiPanel,
        |_panel, _attr| fired.set(true),
        |_panel, _attr, _value| fired.set(true),
    );
    assert!(fired.get());
}

#[test]
fn behavioral_literals_verbatim() {
    // S6 — the literals across BOTH paths: «hide-none-option»
    // in both (:144 remove / :147 set); the «true» VALUE only
    // on the set path (:147).
    let (removed_true, set_true) = run(true);
    let (removed_false, set_false) = run(false);
    assert_eq!(removed_true[0].0, "hide-none-option");
    assert!(set_true.is_empty());
    assert!(removed_false.is_empty());
    assert_eq!(set_false[0].0, "hide-none-option");
    assert_eq!(set_false[0].1, "true");
}

#[test]
fn behavioral_false_is_the_set_path() {
    // S7 — the falsy leg: false routes to the SET path with the
    // «true» value (the host passes the resolved boolean — the
    // caller side computes Boolean(emoji)).
    let (_, set) = run(false);
    assert_eq!(set.len(), 1);
    assert_eq!(set[0].1, "true");
}

#[test]
fn purity_deterministic() {
    // S5 — purity: identical inputs, identical op logs (x2).
    let run_both = || (run(true), run(false));
    assert_eq!(run_both(), run_both());
}
