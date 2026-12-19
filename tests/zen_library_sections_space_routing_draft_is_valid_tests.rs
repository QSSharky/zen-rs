// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room units under test: `#draftIsValid()` —
// `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:287-301`
// (Q1702): the draft validator getter (the draft family — pairs
// with `save_draft`). Pins from probe b318_probe.js (23/23 — Node
// v24 host-language reimplementation). The leading-`#` drops in
// the Rust name (the module convention).
use rewritten_rust::zen::library::sections::space_routing::{draft_is_valid, Draft};
use std::cell::RefCell;

fn draft(reference: &str, match_type: &str) -> Draft {
    Draft {
        id: Some(1),
        reference: reference.to_string(),
        match_type: match_type.to_string(),
        open_in: "x".to_string(),
    }
}

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_null_draft_false_no_regex() {
    // V1: the draft is ABSENT (the `?.` chain — None) — undefined
    // is falsy -> FALSE without ANY further read; the regex leg
    // NEVER fires.
    let regex_calls = RefCell::new(0usize);
    let r = draft_is_valid(None, |_: &str| {
        *regex_calls.borrow_mut() += 1;
        Ok(())
    });
    assert!(!r);
    assert_eq!(*regex_calls.borrow(), 0);
}

#[test]
fn unit_empty_reference_false() {
    // V2: the empty reference is falsy -> FALSE; the regex leg
    // NEVER fires (even for matchType "regex").
    let regex_calls = RefCell::new(0usize);
    let d = draft("", "regex");
    let r = draft_is_valid(Some(&d), |_: &str| {
        *regex_calls.borrow_mut() += 1;
        Ok(())
    });
    assert!(!r);
    assert_eq!(*regex_calls.borrow(), 0);
}

#[test]
fn unit_whitespace_reference_false() {
    // V3: a whitespace-only reference trims to empty -> falsy ->
    // FALSE (the Rust trim == the JS trim whitespace family).
    let d = draft("   ", "contains");
    assert!(!draft_is_valid(Some(&d), |_| Ok(())));
}

#[test]
fn unit_non_regex_match_type_true() {
    // V4: any matchType EXCEPT the verbatim "regex" answers TRUE —
    // the regex construction NEVER fires.
    let regex_calls = RefCell::new(0usize);
    let d = draft("abc", "contains");
    let r = draft_is_valid(Some(&d), |_: &str| {
        *regex_calls.borrow_mut() += 1;
        Ok(())
    });
    assert!(r);
    assert_eq!(*regex_calls.borrow(), 0);
}

#[test]
fn unit_regex_valid_true_construct_once() {
    // V5: matchType "regex" + a valid pattern — the construction
    // seam fires EXACTLY ONCE with the TRIMMED pattern and the
    // answer is TRUE.
    let regex_calls = RefCell::new(0usize);
    let seen = RefCell::new(Vec::<String>::new());
    let d = draft("abc.*", "regex");
    let r = draft_is_valid(Some(&d), |p: &str| {
        *regex_calls.borrow_mut() += 1;
        seen.borrow_mut().push(p.to_string());
        Ok(())
    });
    assert!(r);
    assert_eq!(*regex_calls.borrow(), 1);
    assert_eq!(seen.borrow().as_slice(), ["abc.*"]);
}

#[test]
fn unit_regex_invalid_false() {
    // V6: the construction seam Err (the JS catch) -> FALSE.
    let d = draft("[unclosed", "regex");
    let r = draft_is_valid(Some(&d), |_| Err("bad regex".to_string()));
    assert!(!r);
}

#[test]
fn unit_trim_before_construction() {
    // V7: the reference rides TRIMMED into the construction — a
    // whitespace-padded pattern arrives clean.
    let seen = RefCell::new(Vec::<String>::new());
    let d = draft("  abc  ", "regex");
    let r = draft_is_valid(Some(&d), |p: &str| {
        seen.borrow_mut().push(p.to_string());
        Ok(())
    });
    assert!(r);
    assert_eq!(seen.borrow().as_slice(), ["abc"]);
}

#[test]
fn unit_purity_x1000() {
    // V8: the getter is PURE — 1000 identical runs of both paths.
    let d = draft("abc", "contains");
    for _ in 0..1000 {
        assert!(draft_is_valid(Some(&d), |_| Ok(())));
        assert!(!draft_is_valid(None, |_| Ok(())));
    }
}
