// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getConflict` —
// `src/zen/kbs/ZenKeyboardShortcuts.sys.mjs:350`
// (Q1314 — size 6): the stored value verbatim on membership,
// the getDefaultConflict fallback otherwise.
// Citation: ZenKeyboardShortcuts.sys.mjs:350 — the queue row
// Q1314 (own line, exact, no range). Siblings (name-only —
// the B169 audit lesson): `getDefaultConflict` (its own
// early-batch binary — the fallback TARGET, cross-referenced
// below), `setConflict` / `applyDefaultConflicts` (their own
// B183 binaries), `bindingFrom` / `conflictsEnabled` /
// `getShortcut` (their own B182 binaries). Pins from probe
// b183_probe.js GC1-GC5/P-L/P-T2 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::kbs::{get_conflict, get_default_conflict, CONFLICT_DEFAULT_BY_ID};
use std::cell::RefCell;
use std::rc::Rc;

/// The host model — the recorded (hop, id) sequence. Rc — the
/// clones SHARE the one record (the B178 lesson).
type Hops = Rc<RefCell<Vec<(u8, String)>>>;

fn hops() -> Hops {
    Rc::new(RefCell::new(Vec::new()))
}

/// The IN-TEST reference — an explicit table-find model
/// (structurally distinct from the port's seam delegation to
/// `get_default_conflict`).
fn ref_get_conflict(stored: Option<&str>, id: &str) -> String {
    // JS: CONFLICT_VALUES.includes(value) ? value : ...
    if let Some(v) = stored {
        if v == "zen" || v == "website" || v == "ask" {
            return v.to_string();
        }
    }
    // JS: this.getDefaultConflict(id) — the table find.
    CONFLICT_DEFAULT_BY_ID
        .iter()
        .find(|(k, _)| *k == id)
        .map(|(_, v)| v.to_string())
        .unwrap_or_else(|| "ask".to_string())
}

/// The stored-value seam — records the id, answers the fixed
/// stored value.
fn stored_seam(answer: Option<&'static str>, rec: Hops) -> impl FnOnce(&str) -> Option<String> {
    move |id: &str| {
        rec.borrow_mut().push((0, id.to_string()));
        answer.map(str::to_string)
    }
}

/// The table seam — a lookup into the port-owned table.
fn table_seam(id: &str) -> Option<String> {
    CONFLICT_DEFAULT_BY_ID
        .iter()
        .find(|(k, _)| *k == id)
        .map(|(_, v)| v.to_string())
}

#[test]
fn unit_known_value_verbatim() {
    // GC1: a MEMBER stored value passes back VERBATIM (the
    // port neither re-normalizes nor consults the table); the
    // stored seam is called EXACTLY ONCE with the id.
    let rec = hops();
    let got = get_conflict(
        "key_find",
        stored_seam(Some("website"), rec.clone()),
        table_seam,
    );
    assert_eq!(got, "website");
    assert_eq!(*rec.borrow(), vec![(0, "key_find".to_string())]);
}

#[test]
fn unit_membership_before_table() {
    // GC5: the membership check runs BEFORE the table — a
    // stored `zen` on an ABSENT id still answers `zen` (the
    // table is never consulted for the stored value).
    let rec = hops();
    let got = get_conflict(
        "no-such-id",
        stored_seam(Some("zen"), rec.clone()),
        table_seam,
    );
    assert_eq!(got, "zen");
}

#[test]
fn unit_fallback_unknown_and_null() {
    // GC2/GC3: an unknown stored string AND an unset (None)
    // both fall back to the default — `key_find` defaults to
    // `website`.
    let rec = hops();
    let got_bogus = get_conflict(
        "key_find",
        stored_seam(Some("bogus"), rec.clone()),
        table_seam,
    );
    assert_eq!(got_bogus, "website");
    let got_null = get_conflict("key_find", stored_seam(None, rec.clone()), table_seam);
    assert_eq!(got_null, "website");
}

#[test]
fn unit_absent_unset_is_ask() {
    // GC4: an absent id + unset stored answers `ask` — the
    // `?? CONFLICT_ASK` leg of getDefaultConflict.
    let rec = hops();
    let got = get_conflict("no-such-id", stored_seam(None, rec.clone()), table_seam);
    assert_eq!(got, "ask");
}

#[test]
fn unit_reference_and_sibling_equivalence() {
    // The port equals the IN-TEST reference (the table-find
    // model) across the matrix — AND the fallback path equals
    // the SIBLING port `get_default_conflict` called directly
    // (the family cross-reference: the delegation target).
    let cases: Vec<(Option<&str>, &str)> = vec![
        (Some("zen"), "key_find"),
        (Some("bogus"), "key_find"),
        (None, "key_find"),
        (None, "no-such-id"),
        (Some("ask"), "key_close"),
        (Some("website"), "no-such-id"),
    ];
    for (stored, id) in cases {
        let rec = hops();
        let got = get_conflict(id, stored_seam(stored, rec.clone()), table_seam);
        assert_eq!(got, ref_get_conflict(stored, id), "{:?} {:?}", stored, id);
    }
    // The sibling cross-reference: the fallback answer equals
    // get_default_conflict(id, table_seam) for the fallback
    // cases.
    let rec = hops();
    let got = get_conflict("no-such-id", stored_seam(None, rec), table_seam);
    assert_eq!(got, get_default_conflict("no-such-id", table_seam));
}

#[test]
fn unit_purity_x1000() {
    // P-L: 1000 invocations — BYTE-IDENTICAL answers; the hop
    // count tracks invocations.
    let rec = hops();
    let h = rec.clone();
    for _ in 0..1000 {
        let got = get_conflict(
            "key_find",
            stored_seam(Some("bogus"), h.clone()),
            table_seam,
        );
        assert_eq!(got, "website");
    }
    assert_eq!(rec.borrow().len(), 1000);
}

#[test]
fn security_inputs_are_data() {
    // SECURITY: id and the stored value reach the port ONLY as
    // immutable data — an injection-shaped stored value is NOT
    // a member (falls back), an injection-shaped id is never
    // found (asks); no panic, no escape.
    let rec = hops();
    let got = get_conflict(
        "'; drop--",
        stored_seam(Some("<script>"), rec.clone()),
        table_seam,
    );
    assert_eq!(got, "ask");
    assert_eq!(*rec.borrow(), vec![(0, "'; drop--".to_string())]);
}
