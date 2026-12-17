// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `ChromeUtils.defineLazyGetter(lazy,
// "appContentWrapper", ...)` — `src/zen/library/ZenLibrary.mjs:42`
// (Q1329 — size 3): the app-content lazy getter — the getter body
// returns document.getElementById("zen-appcontent-wrapper").
// Citation: ZenLibrary.mjs:42 — the queue row Q1329 (own line,
// exact, no range). Sibling (name-only — the B169 audit lesson):
// the toast-container twin (Q1330 — its own binary; the
// module-split pair — the B173/B175 precedent). Pins from probe
// b179_probe.js L1/N1-N3/L3/P-L/P-T2 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::lazy_getter_app_content::define_lazy_getter;
use std::cell::Cell;

/// The IN-TEST element marker — the opaque element identity
/// carrier (the port is generic in the element type — the B172/B177
/// precedent; the seam's answer passes back by identity).
#[derive(Debug, PartialEq)]
struct ElementTag(String);

/// The IN-TEST reference — the ID built from TWO fragments
/// (structurally distinct code path from the port's literal — the
/// B174 fragment-reference template).
fn ref_id() -> String {
    format!("zen-{}-wrapper", "appcontent")
}

#[test]
fn unit_id_literal_verbatim() {
    // L1: the seam receives the ID «zen-appcontent-wrapper»
    // VERBATIM — no trimming, no case change, no drift.
    let seen = Cell::new(false);
    let answer = define_lazy_getter(|id: &str| {
        seen.set(id == "zen-appcontent-wrapper");
        None::<ElementTag>
    });
    assert!(seen.get());
    assert!(answer.is_none());
}

#[test]
fn unit_missing_element_is_none() {
    // N1: a MISSING element answers None (getElementById's null
    // contract — NOT Some, NOT a panic).
    let answer = define_lazy_getter(|_id: &str| None::<ElementTag>);
    assert!(answer.is_none());
}

#[test]
fn unit_element_identity_passes_back() {
    // N2: the present element passes back BY IDENTITY (the port
    // does not rebuild, wrap or copy it).
    let el = ElementTag("wrapper".to_string());
    let answer = define_lazy_getter(move |_id: &str| Some(el));
    assert_eq!(answer, Some(ElementTag("wrapper".to_string())));
}

#[test]
fn unit_one_seam_call_per_invocation() {
    // N3: EXACTLY ONE seam call per getter invocation (the body
    // is a single expression — no double-query).
    let calls = Cell::new(0usize);
    let _answer = define_lazy_getter(|_id: &str| {
        calls.set(calls.get() + 1);
        None::<ElementTag>
    });
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_reference_equivalence() {
    // The port's ID equals the IN-TEST reference (the
    // fragment-built literal) — and the port forwards THAT id.
    // (Rc-shared record — the B178 lesson: a plain clone would be
    // an INDEPENDENT slot.)
    let seen = std::rc::Rc::new(std::cell::RefCell::new(String::new()));
    let s = seen.clone();
    let _answer = define_lazy_getter(move |id: &str| {
        *s.borrow_mut() = id.to_string();
        None::<ElementTag>
    });
    assert_eq!(*seen.borrow(), ref_id());
    assert_eq!(*seen.borrow(), "zen-appcontent-wrapper");
}

#[test]
fn unit_purity_x1000() {
    // P-L: 1000 invocations — each answers from the seam verbatim;
    // the call count tracks invocations (the ONE-TIME caching is
    // FFI-side — recorded, not modelled).
    let calls = Cell::new(0usize);
    for _ in 0..1000 {
        let _answer = define_lazy_getter(|_id: &str| {
            calls.set(calls.get() + 1);
            None::<ElementTag>
        });
    }
    assert_eq!(calls.get(), 1000);
}

#[test]
fn security_id_is_port_owned() {
    // SECURITY: the ID is a PORT-OWNED literal — the port takes
    // ONLY the seam closure; no argument of the port can steer the
    // queried id (an injection-shaped id is not even expressible);
    // the seam receives an immutable &str. No DOM beyond the single
    // injected hop, no panic.
    // (Rc-shared record — the B178 lesson.)
    let seen = std::rc::Rc::new(std::cell::RefCell::new(String::new()));
    let s = seen.clone();
    let answer = define_lazy_getter(move |id: &str| {
        *s.borrow_mut() = id.to_string();
        None::<ElementTag>
    });
    assert!(answer.is_none());
    assert!(!seen.borrow().contains('\n'));
    assert!(!seen.borrow().contains(';'));
    assert!(!seen.borrow().contains('<'));
}
