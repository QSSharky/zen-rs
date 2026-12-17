// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#onRenameKeyDown(workspace, event)` —
// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:845`
// (Q1753 — size 7): `if (event.key === "Enter") { this
// .#commitRename(workspace, event); } else if (event.key ===
// "Escape") { this.renaming = null; }` — the STRICT-EQUALITY key
// dispatch with a silent tail. Citation: ZenLibrarySpacesSection.mjs
// :845 — the queue row Q1753 (own line, exact, no range). Pins from
// probe b213_probe.js P4 (Node v24 host-language reimplementation;
// NOT original-code runs).
use rewritten_rust::zen::library::on_rename_key_down;
use std::cell::Cell;

/// The IN-TEST reference — an independent dispatch model.
fn ref_keydown(key: &str) -> (bool, bool) {
    // JS: Enter → commit; Escape → clear; ANY other key → silent.
    if key == "Enter" {
        (true, false)
    } else if key == "Escape" {
        (false, true)
    } else {
        (false, false)
    }
}

#[test]
fn unit_enter_commits() {
    // P4: «Enter» → the commit leg ONCE, the clear leg zero.
    let commits = Cell::new(0);
    let clears = Cell::new(0);
    on_rename_key_down(
        "Enter",
        || commits.set(commits.get() + 1),
        || clears.set(clears.get() + 1),
    );
    assert_eq!(commits.get(), 1);
    assert_eq!(clears.get(), 0);
}

#[test]
fn unit_escape_clears() {
    // P4: «Escape» → the clear leg ONCE, the commit leg zero.
    let commits = Cell::new(0);
    let clears = Cell::new(0);
    on_rename_key_down(
        "Escape",
        || commits.set(commits.get() + 1),
        || clears.set(clears.get() + 1),
    );
    assert_eq!(commits.get(), 0);
    assert_eq!(clears.get(), 1);
}

#[test]
fn unit_other_key_silent() {
    // P4: ANY other key («Tab») → NEITHER leg runs (the silent
    // else-if tail).
    let commits = Cell::new(0);
    let clears = Cell::new(0);
    on_rename_key_down(
        "Tab",
        || commits.set(commits.get() + 1),
        || clears.set(clears.get() + 1),
    );
    assert_eq!(commits.get(), 0);
    assert_eq!(clears.get(), 0);
}

#[test]
fn unit_case_sensitive_exact() {
    // The STRICT-equality QUIRK: «enter» (lowercase), «ENTER»,
    // «Escape » (trailing space) and «» (empty) are ALL silent —
    // only the EXACT literals «Enter» / «Escape» match.
    for key in ["enter", "ENTER", "Escape ", " Enter", ""] {
        let commits = Cell::new(0);
        let clears = Cell::new(0);
        on_rename_key_down(
            key,
            || commits.set(commits.get() + 1),
            || clears.set(clears.get() + 1),
        );
        assert_eq!(commits.get(), 0, "key {key:?} must not commit");
        assert_eq!(clears.get(), 0, "key {key:?} must not clear");
    }
}

#[test]
fn unit_legs_exclusive() {
    // The two legs are MUTUALLY EXCLUSIVE per call (the else-if
    // chain): one key fires exactly one leg.
    for key in ["Enter", "Escape", "F1"] {
        let legs = Cell::new(0);
        on_rename_key_down(
            key,
            || legs.set(legs.get() + 1),
            || legs.set(legs.get() + 1),
        );
        let expect = if key == "F1" { 0 } else { 1 };
        assert_eq!(legs.get(), expect, "key {key:?}");
    }
}

#[test]
fn unit_security_extreme_no_panic() {
    // Security pin: the empty key and a LONG key (10k chars) are
    // silent — no panic, no leg.
    let long = "x".repeat(10_000);
    for key in ["", long.as_str()] {
        let commits = Cell::new(0);
        let clears = Cell::new(0);
        on_rename_key_down(
            key,
            || commits.set(commits.get() + 1),
            || clears.set(clears.get() + 1),
        );
        assert_eq!(commits.get(), 0);
        assert_eq!(clears.get(), 0);
    }
}

#[test]
fn family_pair_empty_semantics() {
    // Family pin: the EMPTY-STRING semantics contrast — the B212
    // space_of ??-chain treats «» as a LEGITIMATE Some value (the
    // short-circuit wins); this dispatch treats «» as a NON-matching
    // key (silent tail); witness: the same empty input produces
    // Some(«») on one port and zero legs on the other.
    let value = rewritten_rust::zen::library::space_of(1, |_, _| Some(String::new()), |_, _| None);
    assert_eq!(value, Some(String::new()), "space_of: empty wins ??");
    let commits = Cell::new(0);
    on_rename_key_down("", || commits.set(commits.get() + 1), || ());
    assert_eq!(commits.get(), 0, "keydown: empty is silent");
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift (the i%4 spread cycles
    // Enter / Escape / Tab / empty).
    for i in 0..1000 {
        let key = match i % 4 {
            0 => "Enter",
            1 => "Escape",
            2 => "Tab",
            _ => "",
        };
        let (expect_commit, expect_clear) = ref_keydown(key);
        let commits = Cell::new(0);
        let clears = Cell::new(0);
        on_rename_key_down(
            key,
            || commits.set(commits.get() + 1),
            || clears.set(clears.get() + 1),
        );
        assert_eq!(commits.get(), if expect_commit { 1 } else { 0 }, "case {i}");
        assert_eq!(clears.get(), if expect_clear { 1 } else { 0 }, "case {i}");
    }
}
