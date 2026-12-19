// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B373 (2026-12-20): backs queue Q2609 currentProfile setter —
// original ZenSpaceCreation.mjs:329 (the getter Q2610 :334 —
// the MIRROR leg). Ground truth: probe b373_probe.js 29/29 (pins
// P1-P8). The family-pair import ({current_profile,
// set_current_profile}) supplies the canonical segment the R4
// citation edge requires (the B128 #25 precedent — the get/set
// pair SHARES the canonical name; the getter occupies it, the
// setter takes the set_ prefix).
#![forbid(unsafe_code)]

use rewritten_rust::zen::spaces::current_profile;
use rewritten_rust::zen::spaces::set_current_profile;
use std::cell::RefCell;

// ================= set_current_profile (Q2609) =================

#[test]
fn behavioral_set_label_write() {
    // P1 — the label write fires with profile.name (:330) and
    // the port RETURNS the id (:331 — the written-state return;
    // the B361 convention).
    let order: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let got = set_current_profile("Profile X", 5, |n| order.borrow_mut().push(n.to_string()));
    assert_eq!(got, 5);
    assert_eq!(order.borrow().clone(), vec!["Profile X".to_string()]);
}

#[test]
fn behavioral_set_name_verbatim() {
    // P1b — the name rides byte-identical to the label write
    // (:330 — the pass-through; the port does NOT touch it).
    let seen: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let _ = set_current_profile("Zen Profile 7 \"x\"", 1, |n| {
        seen.borrow_mut().push(n.to_string())
    });
    assert_eq!(
        seen.borrow().clone(),
        vec!["Zen Profile 7 \"x\"".to_string()]
    );
}

#[test]
fn behavioral_set_id_zero() {
    // P2 — id = 0 is a VALID write (the falsy trap: 0 WRITES,
    // not skips — the default-profile call shape in
    // connectedCallback (name-only)).
    assert_eq!(set_current_profile("Default", 0, |_| {}), 0);
}

#[test]
fn behavioral_set_id_negative() {
    // P3 — the negative id rides through (the i64 domain).
    assert_eq!(set_current_profile("n", -3, |_| {}), -3);
}

#[test]
fn behavioral_set_id_large() {
    // P3b — the large id rides through (the i64 domain edge).
    assert_eq!(set_current_profile("b", i64::MAX, |_| {}), i64::MAX);
}

#[test]
fn behavioral_set_empty_name() {
    // P4 — the EMPTY name is valid (:330 unconditional — the
    // write fires with "").
    let seen: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let got = set_current_profile("", 9, |n| seen.borrow_mut().push(n.to_string()));
    assert_eq!(got, 9);
    assert_eq!(seen.borrow().clone(), vec![String::new()]);
}

#[test]
fn behavioral_set_single_label_call() {
    // The leg count: the label seam fires EXACTLY once (:330 —
    // the single write; the id write is the return — no seam).
    let calls = RefCell::new(0u32);
    let _ = set_current_profile("Z", 7, |_| *calls.borrow_mut() += 1);
    assert_eq!(*calls.borrow(), 1);
}

#[test]
fn purity_set_deterministic() {
    // P8 — purity: identical inputs, identical outputs (x2).
    let run = || {
        let labels: RefCell<Vec<String>> = RefCell::new(Vec::new());
        let id = set_current_profile("Z", 7, |n| labels.borrow_mut().push(n.to_string()));
        let out = (id, labels.borrow().clone());
        out
    };
    assert_eq!(run(), run());
}

// ================= current_profile (Q2610) =================

#[test]
fn behavioral_get_undefined_null() {
    // P5 — the UNDEFINED-initialization quirk: the field has NO
    // class initializer — stored None (never set) -> None (:335).
    assert_eq!(current_profile(None), None);
}

#[test]
fn behavioral_get_value_rides() {
    // P6 — the stored value rides through (:335).
    assert_eq!(current_profile(Some(5)), Some(5));
}

#[test]
fn behavioral_get_zero_rides() {
    // P6b — the stored 0 rides through (the falsy trap: 0 is a
    // VALID stored id — Some(0), not None).
    assert_eq!(current_profile(Some(0)), Some(0));
}

#[test]
fn behavioral_get_negative_rides() {
    // The negative stored id rides through (the i64 domain).
    assert_eq!(current_profile(Some(-3)), Some(-3));
}

#[test]
fn behavioral_get_family_roundtrip() {
    // P7 — the family round-trip: set(3) -> the host stores the
    // written state -> get answers 3 (:331 -> :335 — the pair;
    // the B128 family shape).
    let stored = set_current_profile("P", 3, |_| {});
    assert_eq!(current_profile(Some(stored)), Some(3));
}

#[test]
fn behavioral_get_large_rides() {
    // The large stored id rides through (the i64 domain edge —
    // the port does NOT touch the value; the B128
    // cosmetic-attribution note: the honest shape is the
    // stored-value read).
    assert_eq!(current_profile(Some(i64::MAX)), Some(i64::MAX));
}

#[test]
fn purity_get_deterministic() {
    // P8 — purity: identical inputs, identical outputs (x2).
    assert_eq!(current_profile(Some(7)), current_profile(Some(7)));
}
