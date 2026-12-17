// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `static get isLibraryOpen()` —
// `src/zen/library/ZenLibrary.mjs:181`
// (Q1336 — size 4): the open-state reader — the getInstance
// hop is host-side; `lib?.#isOpen` PROPAGATES the absence
// (null instance → None, NOT Some(false)); the #isOpen field
// is the BOOL domain read through the field-reader seam.
// Citation: ZenLibrary.mjs:181 — the queue row Q1336 (own
// line, exact, no range). Siblings (name-only — the B169
// audit lesson): `isLibrarySlightlyOpen` (its own B188 binary
// — the homogeneous pair), `libraryProgress` / `libraryOnRight`
// (the static-getter cluster — their own early-batch binaries).
// Pins from probe b188_probe.js IO1-IO3/AS1/P-L/P-T2 (Node
// v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::{is_library_open, ZenLibrary};
use std::cell::RefCell;
use std::rc::Rc;

/// The host model — the recorded seam invocations. Rc — the
/// clones SHARE the one record (the B178 lesson).
type Seams = Rc<RefCell<Vec<usize>>>;

fn seams() -> Seams {
    Rc::new(RefCell::new(Vec::new()))
}

/// The IN-TEST reference — the optional-field model (a carrier
/// struct holding the field; the getter reads it; an absent
/// carrier yields None — the `?.` propagation). Structurally
/// distinct from the port's `instance.map`.
struct OpenCarrier {
    is_open: bool,
}

impl OpenCarrier {
    fn get(&self) -> bool {
        self.is_open
    }
}

fn ref_is_open(carrier: Option<OpenCarrier>) -> Option<bool> {
    match carrier {
        Some(c) => Some(c.get()),
        None => None, // JS: lib?.#isOpen — undefined propagates
    }
}

#[test]
fn unit_present_value_verbatim() {
    // IO1/IO3: a PRESENT instance yields the field value
    // VERBATIM (true AND false — no coercion, no folding).
    let lib = ZenLibrary::new();
    assert_eq!(is_library_open(Some(&lib), |_| true), Some(true));
    assert_eq!(is_library_open(Some(&lib), |_| false), Some(false));
}

#[test]
fn unit_absent_instance_propagates_none() {
    // IO2: an ABSENT instance yields None — NOT Some(false)
    // (the `?.` chain PROPAGATES the absence; the field value
    // is NEVER invented for a missing instance).
    assert_eq!(is_library_open(None, |_| true), None);
    assert_eq!(is_library_open(None, |_| false), None);
}

#[test]
fn unit_seam_invocation_count() {
    // The field-reader seam runs EXACTLY ONCE for a present
    // instance and ZERO times for an absent one (the `?.`
    // short-circuit — the seam never runs on None).
    let log1 = seams();
    let s = log1.clone();
    let lib = ZenLibrary::new();
    let _ = is_library_open(Some(&lib), move |_| {
        s.borrow_mut().push(0);
        true
    });
    assert_eq!(log1.borrow().len(), 1);

    let log2 = seams();
    let s2 = log2.clone();
    let _ = is_library_open(None, move |_| {
        s2.borrow_mut().push(0);
        false
    });
    assert_eq!(log2.borrow().len(), 0); // the seam NEVER runs on None
}

#[test]
fn unit_reference_equivalence() {
    // The port equals the IN-TEST reference (the optional-field
    // carrier model) across the matrix — present-true /
    // present-false / absent.
    let lib = ZenLibrary::new();
    for (present, field, want) in [
        (true, true, Some(true)),
        (true, false, Some(false)),
        (false, true, None), // the field value is IRRELEVANT when absent
        (false, false, None),
    ] {
        let carrier = present.then(|| OpenCarrier { is_open: field });
        let got = if present {
            is_library_open(Some(&lib), |_| field)
        } else {
            is_library_open(None, |_| field)
        };
        assert_eq!(got, want);
        assert_eq!(ref_is_open(carrier), want);
    }
}

#[test]
fn unit_purity_x1000() {
    // P-L: 1000 invocations — IDENTICAL answers (the port is
    // stateless; the field value is data).
    let lib = ZenLibrary::new();
    for _ in 0..1000 {
        assert_eq!(is_library_open(Some(&lib), |_| true), Some(true));
        assert_eq!(is_library_open(Some(&lib), |_| false), Some(false));
        assert_eq!(is_library_open(None, |_| true), None);
    }
}

#[test]
fn unit_family_sibling_shape() {
    // Family pin: the static-getter cluster shares the shape —
    // an absent instance propagates None for the FIELD-READING
    // siblings (library_progress / library_on_right), while the
    // comparison sibling (is_library_slightly_open) coerces to
    // false — the asymmetry is the family's signature (AS1).
    let lib = ZenLibrary::new();
    use rewritten_rust::zen::library::{library_on_right, library_progress};
    // Present → the field value via the seam.
    assert_eq!(library_progress(Some(&lib), |_| 0.5), Some(0.5));
    assert_eq!(library_on_right(Some(&lib), |_| true), Some(true));
    // Absent → None for BOTH field-reading siblings.
    assert_eq!(library_progress(None, |_| 0.5), None);
    assert_eq!(library_on_right(None, |_| true), None);
    // The pair member: absent → None (field-reading), matching.
    assert_eq!(is_library_open(None, |_| true), None);
}

#[test]
fn security_field_value_is_data() {
    // SECURITY: the field value + the instance reach the port
    // ONLY as immutable data (bool / &ZenLibrary) — no string,
    // no injection surface; the answer is a plain Option<bool>.
    // No panic, no escape.
    let lib = ZenLibrary::new();
    assert_eq!(is_library_open(Some(&lib), |_| true), Some(true));
    assert_eq!(is_library_open(Some(&lib), |_| false), Some(false));
    assert_eq!(is_library_open(None, |_| true), None);
}
