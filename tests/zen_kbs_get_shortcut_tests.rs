// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getShortcut` —
// `src/zen/kbs/ZenKeyboardShortcuts.sys.mjs:507`
// (Q1321 — size 3): the two-hop delegation —
// #customKeysFor(window).getKeyData(id).
// Citation: ZenKeyboardShortcuts.sys.mjs:507 — the queue row
// Q1321 (own line, exact, no range). Siblings (name-only —
// the B169 audit lesson): `bindingFrom` / `bindingFromLegacy`
// / `conflictsEnabled` (their own binaries) and
// `bindingFromAttributes` (its own early-batch binary). Pins
// from probe b182_probe.js GS1-GS3/P-L/P-T2 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::kbs::get_shortcut;
use std::cell::RefCell;
use std::rc::Rc;

/// The host model — the recorded (hop, payload) sequence:
/// 0 = carrier built (window seen), 1 = get_key_data queried
/// (id seen). Rc — the clones SHARE the one record (the B178
/// lesson).
type Hops = Rc<RefCell<Vec<(u8, String)>>>;

fn hops() -> Hops {
    Rc::new(RefCell::new(Vec::new()))
}

/// The IN-TEST reference — the table-lookup model (the carrier
/// resolves the window to an answer table; getKeyData(id) is
/// a lookup — structurally distinct from the closure chain).
fn ref_two_hop<E: Clone>(
    answers: &std::collections::HashMap<String, E>,
    window: &str,
    id: &str,
) -> Option<E> {
    // The carrier construction only FORWARDS the window (the
    // host plumbing); the lookup answers.
    let _carrier_window = window;
    answers.get(id).cloned()
}

#[test]
fn unit_two_hop_answer_verbatim() {
    // GS1: the answer passes back VERBATIM (the port neither
    // rebuilds nor wraps it — E stays opaque; the carrier is
    // the unit type — its content is host-side plumbing).
    let answer = "SHORTCUT-DATA";
    let got = get_shortcut(
        "WINDOW",
        "my-id",
        |_w: &str| (),
        move |_c: &(), _id: &str| Some(answer),
    );
    assert_eq!(got, Some(answer));
}

#[test]
fn unit_id_forwarded_verbatim() {
    // GS1/P-T2: the id reaches the SECOND hop EXACTLY (no
    // trimming, no case change, no drift).
    let hops = hops();
    let h = hops.clone();
    let got = get_shortcut(
        "WINDOW",
        "my-shortcut-id",
        |_w: &str| (),
        move |_c: &(), id: &str| {
            h.borrow_mut().push((1, id.to_string()));
            Some(id.to_string())
        },
    );
    assert_eq!(got.as_deref(), Some("my-shortcut-id"));
    assert_eq!(*hops.borrow(), vec![(1, "my-shortcut-id".to_string())]);
}

#[test]
fn unit_null_answer_none_contract() {
    // GS2: the JSDoc `|null` contract — a null answer is None
    // (not Some, not a panic).
    let got = get_shortcut(
        "WINDOW",
        "missing",
        |_w: &str| (),
        |_c: &(), _id: &str| None::<&str>,
    );
    assert_eq!(got, None);
}

#[test]
fn unit_exactly_one_call_per_hop() {
    // GS3: exactly ONE carrier build (the window forwarded to
    // it) + ONE data query per invocation.
    let hops = hops();
    let h0 = hops.clone();
    let h1 = hops.clone();
    let _got = get_shortcut(
        "WINDOW",
        "id",
        move |w: &str| {
            h0.borrow_mut().push((0, w.to_string()));
        },
        move |_c: &(), id: &str| {
            h1.borrow_mut().push((1, id.to_string()));
            Some(id.to_string())
        },
    );
    assert_eq!(
        *hops.borrow(),
        vec![(0, "WINDOW".to_string()), (1, "id".to_string())]
    );
}

#[test]
fn unit_reference_equivalence() {
    // The port equals the IN-TEST reference (the table-lookup
    // model) across the matrix — the seams answer FROM the
    // table (the carrier ignores the window's content).
    let mut table: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    table.insert("ctrl-k".to_string(), "Ctrl+K".to_string());
    for (window, id) in [
        ("W1", "ctrl-k"),
        ("W2", "ctrl-k"),
        ("W1", "absent"),
        ("W2", "absent"),
    ] {
        let t = table.clone();
        let got = get_shortcut(
            window,
            id,
            move |_w: &str| t.clone(),
            move |c: &std::collections::HashMap<String, String>, id: &str| c.get(id).cloned(),
        );
        assert_eq!(got, ref_two_hop(&table, window, id), "{} {}", window, id);
    }
}

#[test]
fn unit_purity_x1000() {
    // P-L: 1000 invocations — BYTE-IDENTICAL answers; the
    // query count tracks invocations (1000 hops).
    let hops = hops();
    for _ in 0..1000 {
        let h = hops.clone();
        let got = get_shortcut(
            "WINDOW",
            "id",
            |_w: &str| (),
            move |_c: &(), id: &str| {
                h.borrow_mut().push((1, id.to_string()));
                Some(id.to_string())
            },
        );
        assert_eq!(got.as_deref(), Some("id"));
    }
    assert_eq!(hops.borrow().len(), 1000);
}

#[test]
fn security_window_opaque_id_is_data() {
    // SECURITY: the window is an OPAQUE generic (the port never
    // inspects it — only forwards it to the carrier seam); the
    // id reaches the second hop as immutable DATA — an
    // injection-shaped id is carried verbatim (never
    // evaluated). No panic, no escape.
    struct OpaqueWindow; // no member surface — opacity pinned
    let hops = hops();
    let h = hops.clone();
    let got = get_shortcut(
        &OpaqueWindow,
        "'; drop--",
        |_w: &OpaqueWindow| (),
        move |_c: &(), id: &str| {
            h.borrow_mut().push((1, id.to_string()));
            Some(id.to_string())
        },
    );
    assert_eq!(got.as_deref(), Some("'; drop--"));
    assert_eq!(*hops.borrow(), vec![(1, "'; drop--".to_string())]);
}
