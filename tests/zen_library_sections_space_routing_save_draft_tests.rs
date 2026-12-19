// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room units under test: `#saveDraft()` —
// `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:303-314`
// (Q1703): the draft saver (the draft family — the guard leg is
// the Q1702 getter via seam). Pins from probe b318_probe.js
// (23/23 — Node v24 host-language reimplementation). The
// leading-`#` drops in the Rust name (the module convention).
use rewritten_rust::zen::library::sections::space_routing::{save_draft, Draft};
use std::cell::RefCell;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_guard_invalid_zero_legs() {
    // S1: the invalid guard — the draft_valid seam false -> ZERO
    // legs (early return; no create, no update, no save/close/load).
    let calls = RefCell::new(Vec::<&'static str>::new());
    save_draft(
        &Draft {
            id: Some(1),
            reference: "a".to_string(),
            match_type: "contains".to_string(),
            open_in: "x".to_string(),
        },
        || false,
        || {
            calls.borrow_mut().push("create");
            99
        },
        |_: u64, _: &str, _: &str, _: &str| calls.borrow_mut().push("update"),
        || calls.borrow_mut().push("save"),
        || calls.borrow_mut().push("close"),
        || calls.borrow_mut().push("load"),
    );
    assert!(calls.borrow().is_empty());
}

#[test]
fn unit_present_id_skips_create() {
    // S2: the present id — the `??` coalescence does NOT fire the
    // create leg; the id rides VERBATIM into the update.
    let calls = RefCell::new(Vec::<&'static str>::new());
    let seen = RefCell::new(Vec::<u64>::new());
    save_draft(
        &Draft {
            id: Some(42),
            reference: "a".to_string(),
            match_type: "contains".to_string(),
            open_in: "x".to_string(),
        },
        || true,
        || {
            calls.borrow_mut().push("create");
            99
        },
        |id: u64, _: &str, _: &str, _: &str| {
            calls.borrow_mut().push("update");
            seen.borrow_mut().push(id);
        },
        || {},
        || {},
        || {},
    );
    assert!(!calls.borrow().iter().any(|c| *c == "create"));
    assert_eq!(seen.borrow().as_slice(), [42u64]);
}

#[test]
fn unit_null_id_fires_create_once() {
    // S3: the null id (None) — the `??` coalescence fires the
    // create leg EXACTLY ONCE; its result becomes the id.
    let created = RefCell::new(0usize);
    let seen = RefCell::new(Vec::<u64>::new());
    save_draft(
        &Draft {
            id: None,
            reference: "a".to_string(),
            match_type: "contains".to_string(),
            open_in: "x".to_string(),
        },
        || true,
        || {
            *created.borrow_mut() += 1;
            99
        },
        |id: u64, _: &str, _: &str, _: &str| seen.borrow_mut().push(id),
        || {},
        || {},
        || {},
    );
    assert_eq!(*created.borrow(), 1);
    assert_eq!(seen.borrow().as_slice(), [99u64]);
}

#[test]
fn unit_zero_id_not_coalesced() {
    // S3 complement (the `??` vs `||` distinction): a Some(0) id
    // does NOT fire the create leg (`??` fires ONLY on
    // null/undefined) — the 0 id rides VERBATIM.
    let created = RefCell::new(0usize);
    let seen = RefCell::new(Vec::<u64>::new());
    save_draft(
        &Draft {
            id: Some(0),
            reference: "a".to_string(),
            match_type: "contains".to_string(),
            open_in: "x".to_string(),
        },
        || true,
        || {
            *created.borrow_mut() += 1;
            99
        },
        |id: u64, _: &str, _: &str, _: &str| seen.borrow_mut().push(id),
        || {},
        || {},
        || {},
    );
    assert_eq!(*created.borrow(), 0);
    assert_eq!(seen.borrow().as_slice(), [0u64]);
}

#[test]
fn unit_reference_trimmed_in_update() {
    // S4: the spread override — the reference REPLACES with the
    // TRIMMED value.
    let seen = RefCell::new(Vec::<String>::new());
    save_draft(
        &Draft {
            id: Some(1),
            reference: "  a b  ".to_string(),
            match_type: "contains".to_string(),
            open_in: "x".to_string(),
        },
        || true,
        || 99,
        |_: u64, _: &str, r: &str, _: &str| seen.borrow_mut().push(r.to_string()),
        || {},
        || {},
        || {},
    );
    assert_eq!(seen.borrow().as_slice(), ["a b"]);
}

#[test]
fn unit_spread_fields_verbatim() {
    // S5: the spread copy — matchType + openIn ride VERBATIM into
    // the update leg.
    let seen_mt = RefCell::new(Vec::<String>::new());
    let seen_oi = RefCell::new(Vec::<String>::new());
    save_draft(
        &Draft {
            id: Some(1),
            reference: "a".to_string(),
            match_type: "regex".to_string(),
            open_in: "little-window".to_string(),
        },
        || true,
        || 99,
        |_: u64, mt: &str, _: &str, oi: &str| {
            seen_mt.borrow_mut().push(mt.to_string());
            seen_oi.borrow_mut().push(oi.to_string());
        },
        || {},
        || {},
        || {},
    );
    assert_eq!(seen_mt.borrow().as_slice(), ["regex"]);
    assert_eq!(seen_oi.borrow().as_slice(), ["little-window"]);
}

#[test]
fn unit_leg_order_and_once() {
    // S6 + S7: the valid path — the order update -> save -> close
    // -> load, every leg EXACTLY ONCE.
    let calls = RefCell::new(Vec::<&'static str>::new());
    save_draft(
        &Draft {
            id: Some(1),
            reference: "a".to_string(),
            match_type: "contains".to_string(),
            open_in: "x".to_string(),
        },
        || true,
        || 99,
        |_: u64, _: &str, _: &str, _: &str| calls.borrow_mut().push("update"),
        || calls.borrow_mut().push("save"),
        || calls.borrow_mut().push("close"),
        || calls.borrow_mut().push("load"),
    );
    assert_eq!(
        calls.borrow().as_slice(),
        ["update", "save", "close", "load"]
    );
}

#[test]
fn unit_purity_x1000() {
    // S8: the action is PURE — 1000 identical valid runs.
    for _ in 0..1000 {
        let calls = RefCell::new(Vec::<&'static str>::new());
        save_draft(
            &Draft {
                id: Some(1),
                reference: "a".to_string(),
                match_type: "contains".to_string(),
                open_in: "x".to_string(),
            },
            || true,
            || 99,
            |_: u64, _: &str, _: &str, _: &str| calls.borrow_mut().push("update"),
            || calls.borrow_mut().push("save"),
            || calls.borrow_mut().push("close"),
            || calls.borrow_mut().push("load"),
        );
        assert_eq!(
            calls.borrow().as_slice(),
            ["update", "save", "close", "load"]
        );
    }
}
