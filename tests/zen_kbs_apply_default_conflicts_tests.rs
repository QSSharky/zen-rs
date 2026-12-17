// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `applyDefaultConflicts` —
// `src/zen/kbs/ZenKeyboardShortcuts.sys.mjs:380`
// (Q1317 — size 7): the table-order loop + the optional-
// chaining silent-skip quark.
// Citation: ZenKeyboardShortcuts.sys.mjs:380 — the queue row
// Q1317 (own line, exact, no range). Siblings (name-only —
// the B169 audit lesson): `getConflict` / `setConflict`
// (their own B183 binaries), `getDefaultConflict` (its own
// early-batch binary), `bindingFrom` / `conflictsEnabled` /
// `getShortcut` (their own B182 binaries). Pins from probe
// b183_probe.js AD1-AD4/P-L/P-T2 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::kbs::{
    apply_default_conflicts, CONFLICT_DEFAULT_ATTRIBUTE, CONFLICT_DEFAULT_BY_ID, CONFLICT_WEBSITE,
    CONFLICT_ZEN,
};
use std::cell::RefCell;
use std::rc::Rc;

/// The host model — the recorded (id, attribute, value)
/// sequence + the get count. Rc — the clones SHARE the one
/// record (the B178 lesson).
type Rec = Rc<RefCell<(Vec<(String, String, String)>, usize)>>;

fn rec() -> Rec {
    Rc::new(RefCell::new((Vec::new(), 0)))
}

/// The element getter seam — answers Some for the ids in the
/// present set, None otherwise (the `?.`-miss); counts the
/// gets (one per table entry). The element IS the id string
/// (E = String — the borrowed-id return is the B182 E0597
/// lesson: the closure parameter lifetime cannot flow into a
/// fixed E).
fn get_seam<'a>(
    present: std::collections::HashSet<&'a str>,
    rec: Rec,
) -> impl Fn(&(), &str) -> Option<String> + 'a {
    move |_w: &(), id: &str| {
        rec.borrow_mut().1 += 1;
        if present.contains(id) {
            Some(id.to_string())
        } else {
            None
        }
    }
}

/// The attribute writer seam — records (id, attribute, value).
fn set_seam(rec: Rec) -> impl Fn(&String, &str, &str) {
    move |el: &String, attr: &str, value: &str| {
        rec.borrow_mut()
            .0
            .push((el.clone(), attr.to_string(), value.to_string()));
    }
}

/// The IN-TEST reference — an explicit index loop over a
/// CLONED table (structurally distinct from the port's
/// const-array iteration).
fn ref_apply(present: &std::collections::HashSet<&str>) -> Vec<(String, String, String)> {
    let table: Vec<(&str, &str)> = CONFLICT_DEFAULT_BY_ID.to_vec();
    let mut out = Vec::new();
    let mut i = 0;
    while i < table.len() {
        let (id, value) = table[i];
        if present.contains(id) {
            out.push((
                id.to_string(),
                CONFLICT_DEFAULT_ATTRIBUTE.to_string(),
                value.to_string(),
            ));
        }
        i += 1;
    }
    out
}

fn present<'a>(ids: &[&'a str]) -> std::collections::HashSet<&'a str> {
    ids.iter().copied().collect()
}

#[test]
fn unit_table_order_zen_first() {
    // AD1/AD1b: the iteration order is the table INSERTION
    // order — the 17 zen ids FIRST, then the 27 website ids
    // (the JS Map keeps insertion order). With the first zen
    // id + the first website id + the last present: the
    // sequence is zen, website, website.
    let r = rec();
    let pres = present(&["zen-copy-url", "key_find", "zen-library-toggle"]);
    apply_default_conflicts(&(), get_seam(pres, r.clone()), set_seam(r.clone()));
    let seq = r.borrow().0.clone();
    assert_eq!(seq.len(), 3);
    assert_eq!(
        seq[0],
        (
            "zen-copy-url".to_string(),
            CONFLICT_DEFAULT_ATTRIBUTE.to_string(),
            CONFLICT_ZEN.to_string()
        )
    );
    assert_eq!(
        seq[1],
        (
            "key_find".to_string(),
            CONFLICT_DEFAULT_ATTRIBUTE.to_string(),
            CONFLICT_WEBSITE.to_string()
        )
    );
    assert_eq!(
        seq[2],
        (
            "zen-library-toggle".to_string(),
            CONFLICT_DEFAULT_ATTRIBUTE.to_string(),
            CONFLICT_WEBSITE.to_string()
        )
    );
}

#[test]
fn unit_missing_element_silent() {
    // AD2 — the QUARK (recorded, not fixed): the JS
    // OPTIONAL CHAINING `getElementById(id)?.setAttribute` —
    // a MISSING element is SILENTLY SKIPPED (no write, no
    // panic); the get seam still runs for EVERY entry.
    let r = rec();
    let pres = present(&["key_close"]);
    apply_default_conflicts(&(), get_seam(pres, r.clone()), set_seam(r.clone()));
    let (seq, gets) = r.borrow().clone();
    assert_eq!(seq.len(), 1);
    assert_eq!(gets, 44); // one get per table entry
}

#[test]
fn unit_attribute_name_exact() {
    // AD3: EVERY write carries the EXACT attribute name
    // `zen-website-conflict-default` — DASHES (the
    // underscore variant addresses a DIFFERENT attribute).
    let r = rec();
    let pres = present(&["key_find", "key_close", "zen-copy-url"]);
    apply_default_conflicts(&(), get_seam(pres, r.clone()), set_seam(r.clone()));
    let seq = r.borrow().0.clone();
    assert!(seq.iter().all(|t| t.1 == "zen-website-conflict-default"));
    assert!(seq.iter().all(|t| !t.1.contains('_')));
}

#[test]
fn unit_one_call_per_present() {
    // AD4: exactly ONE attribute write per present element —
    // no retries, no duplicates.
    let r = rec();
    let pres = present(&["zen-copy-url", "zen-copy-url-markdown", "key_find"]);
    apply_default_conflicts(&(), get_seam(pres, r.clone()), set_seam(r.clone()));
    assert_eq!(r.borrow().0.len(), 3);
}

#[test]
fn unit_reference_equivalence() {
    // The port equals the IN-TEST reference (the explicit
    // index-loop model over a cloned table) across present
    // sets — including the ALL-present and NONE-present
    // extremes.
    let sets: Vec<Vec<&str>> = vec![
        vec!["zen-copy-url", "key_find", "zen-library-toggle"],
        vec!["key_stop_mac"],
        vec![],
        CONFLICT_DEFAULT_BY_ID.iter().map(|t| t.0).collect(),
    ];
    for ids in sets {
        let pres = present(&ids);
        let r = rec();
        apply_default_conflicts(&(), get_seam(pres.clone(), r.clone()), set_seam(r.clone()));
        assert_eq!(r.borrow().0.clone(), ref_apply(&pres), "{ids:?}");
    }
}

#[test]
fn unit_purity_x1000() {
    // P-L: 1000 invocations — each runs 44 gets; with the
    // full present set each runs 44 writes (byte-identical
    // sequences).
    let r = rec();
    let pres = present(
        &CONFLICT_DEFAULT_BY_ID
            .iter()
            .map(|t| t.0)
            .collect::<Vec<_>>(),
    );
    for _ in 0..1000 {
        apply_default_conflicts(&(), get_seam(pres.clone(), r.clone()), set_seam(r.clone()));
    }
    let (seq, gets) = r.borrow().clone();
    assert_eq!(gets, 44_000);
    assert_eq!(seq.len(), 44_000);
    assert!(seq
        .chunks(44)
        .all(|w| w[0].0 == "zen-copy-url" && w[43].0 == "zen-library-toggle"));
}

#[test]
fn security_window_opaque_elements_are_data() {
    // SECURITY: the window is an OPAQUE generic (the port
    // never inspects it — only forwards it to the get seam);
    // the element type is opaque (the port never touches its
    // members — the writer seam receives it as data). No
    // panic, no escape.
    struct OpaqueWindow; // no member surface — opacity pinned
    let r = rec();
    let pres = present(&["key_find"]);
    let get = |_w: &OpaqueWindow, id: &str| -> Option<()> {
        if pres.contains(id) {
            Some(())
        } else {
            None
        }
    };
    let set = |_el: &(), _attr: &str, _value: &str| {
        r.borrow_mut()
            .0
            .push(("opaque".to_string(), _attr.to_string(), _value.to_string()));
    };
    apply_default_conflicts(&OpaqueWindow, get, set);
    assert_eq!(r.borrow().0.len(), 1);
}
