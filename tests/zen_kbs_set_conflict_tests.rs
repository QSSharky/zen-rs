// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `setConflict` —
// `src/zen/kbs/ZenKeyboardShortcuts.sys.mjs:365`
// (Q1316 — size 9): the membership-gate throw + the
// equal-to-default-stores-NULL quark.
// Citation: ZenKeyboardShortcuts.sys.mjs:365 — the queue row
// Q1316 (own line, exact, no range). Siblings (name-only —
// the B169 audit lesson): `getConflict` / `applyDefaultConflicts`
// (their own B183 binaries), `getDefaultConflict` (its own
// early-batch binary — the equality TARGET), `bindingFrom` /
// `conflictsEnabled` / `getShortcut` (their own B182 binaries).
// Pins from probe b183_probe.js SC1-SC5/P-L/P-T2 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::kbs::{set_conflict, CONFLICT_DEFAULT_BY_ID};
use std::cell::RefCell;
use std::rc::Rc;

/// The host model — the recorded (id, stored) sequence. Rc —
/// the clones SHARE the one record (the B178 lesson).
type Stored = Rc<RefCell<Vec<(String, Option<String>)>>>;

fn stored() -> Stored {
    Rc::new(RefCell::new(Vec::new()))
}

/// The set seam — records (id, stored-answer); the port passes
/// the id VERBATIM and the null-or-value decision.
fn set_seam(rec: Stored) -> impl FnOnce(&str, Option<&str>) {
    move |id: &str, value: Option<&str>| {
        rec.borrow_mut()
            .push((id.to_string(), value.map(str::to_string)));
    }
}

/// The table seam — a lookup into the port-owned table.
fn table_seam(id: &str) -> Option<String> {
    CONFLICT_DEFAULT_BY_ID
        .iter()
        .find(|(k, _)| *k == id)
        .map(|(_, v)| v.to_string())
}

/// The IN-TEST reference — the explicit-decision model
/// (structurally distinct from the port's ternary).
fn ref_set_conflict(id: &str, value: &str) -> Result<Option<String>, String> {
    // JS: if (!CONFLICT_VALUES.includes(value)) throw ...
    if value != "zen" && value != "website" && value != "ask" {
        return Err(format!("Unknown shortcut conflict choice: {value}"));
    }
    // JS: value == this.getDefaultConflict(id) ? null : value
    let default = CONFLICT_DEFAULT_BY_ID
        .iter()
        .find(|(k, _)| *k == id)
        .map(|(_, v)| v.to_string())
        .unwrap_or_else(|| "ask".to_string());
    if value == default {
        Ok(None)
    } else {
        Ok(Some(value.to_string()))
    }
}

#[test]
fn unit_known_value_stored() {
    // SC1: a MEMBER value on a non-default id is stored
    // VERBATIM with the id; the set seam runs EXACTLY ONCE.
    let rec = stored();
    let r = set_conflict("key_find", "zen", table_seam, set_seam(rec.clone()));
    assert!(r.is_ok());
    assert_eq!(
        *rec.borrow(),
        vec![("key_find".to_string(), Some("zen".to_string()))]
    );
}

#[test]
fn unit_throw_exact_message() {
    // SC2/SC2b: an unknown value THROWS — the Result Err
    // carries the EXACT template-literal message (the
    // fragment-reference lesson — the join asserted); the set
    // seam is NEVER called on the throw path.
    let rec = stored();
    let err = set_conflict("key_find", "bogus", table_seam, set_seam(rec.clone())).unwrap_err();
    assert_eq!(err, "Unknown shortcut conflict choice: bogus");
    assert!(rec.borrow().is_empty());
}

#[test]
fn unit_equal_to_default_stores_null() {
    // SC3 — the QUARK (recorded, not fixed): a value EQUAL TO
    // THE DEFAULT is stored as NULL (`key_find` defaults to
    // `website`; setting `website` records None).
    let rec = stored();
    set_conflict("key_find", "website", table_seam, set_seam(rec.clone())).unwrap();
    assert_eq!(*rec.borrow(), vec![("key_find".to_string(), None)]);
}

#[test]
fn unit_ask_on_absent_stores_null() {
    // SC5 — the quark EXTENDS to the fallback: an ABSENT id's
    // default IS `ask` (the `?? CONFLICT_ASK` leg) — setting
    // `ask` records NULL (the equality holds against the
    // fallback answer).
    let rec = stored();
    set_conflict("no-such-id", "ask", table_seam, set_seam(rec.clone())).unwrap();
    assert_eq!(*rec.borrow(), vec![("no-such-id".to_string(), None)]);
}

#[test]
fn unit_reference_equivalence() {
    // The port equals the IN-TEST reference (the
    // explicit-decision model) across the matrix — including
    // the throw message (fragment join).
    let cases: Vec<(&str, &str)> = vec![
        ("key_find", "zen"),
        ("key_find", "website"),
        ("key_find", "bogus"),
        ("no-such-id", "ask"),
        ("no-such-id", "zen"),
        ("key_close", "ask"),
    ];
    for (id, value) in cases {
        let rec = stored();
        let got = set_conflict(id, value, table_seam, set_seam(rec.clone()));
        let want = ref_set_conflict(id, value);
        match want {
            Ok(answer) => {
                assert!(got.is_ok(), "{id} {value}");
                assert_eq!(
                    *rec.borrow(),
                    vec![(id.to_string(), answer)],
                    "{id} {value}"
                );
            }
            Err(msg) => {
                assert_eq!(got.unwrap_err(), msg, "{id} {value}");
                assert!(rec.borrow().is_empty(), "{id} {value}");
            }
        }
    }
}

#[test]
fn unit_purity_x1000() {
    // P-L: 1000 invocations — the SAME decision every time
    // (the port is stateless; the record tracks 1000 sets).
    let rec = stored();
    let r = rec.clone();
    for _ in 0..1000 {
        set_conflict("key_find", "zen", table_seam, set_seam(r.clone())).unwrap();
    }
    assert_eq!(rec.borrow().len(), 1000);
    assert!(rec.borrow().iter().all(|t| t.1 == Some("zen".to_string())));
}

#[test]
fn security_value_is_data() {
    // SECURITY: the value reaches the port ONLY as immutable
    // data — an injection-shaped unknown value is carried
    // VERBATIM into the Err message (never evaluated); a
    // injection-shaped KNOWN-shaped value (the membership
    // list is fixed) cannot pass the gate. No panic.
    let rec = stored();
    let err = set_conflict(
        "'; drop--",
        "<script>alert(1)</script>",
        table_seam,
        set_seam(rec.clone()),
    )
    .unwrap_err();
    assert_eq!(
        err,
        "Unknown shortcut conflict choice: <script>alert(1)</script>"
    );
    assert!(rec.borrow().is_empty());
}
