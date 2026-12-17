// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `stored` (the nested-closure reader)
// — `src/zen/little-window/ZenLittleWindow.sys.mjs:35`
// (Q1772): parseInt base 10 of the xulStore value, then
// Number.isFinite ? Math.max(value, min) : fallback.
// Citation: ZenLittleWindow.sys.mjs:35 — the queue row Q1772
// (own line, exact, no range). Siblings (name-only — the B169
// audit lesson): the `windowSize` getter (Q1771 — its own binary)
// and the `rememberWindowSize` writer (Q1773 — its own binary).
// Pins from probe b178_probe.js S1-S6/P-L/P-T2 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::little_window::chrome::stored;
use std::cell::RefCell;
use std::rc::Rc;

/// The host model — the recorded seam arguments (the B176
/// key-recording pattern; Rc — the clones SHARE the one record).
type Seen = Rc<RefCell<Vec<(String, String, String)>>>;

fn seen() -> Seen {
    Rc::new(RefCell::new(Vec::new()))
}

/// The seam — the recorded slot value (OWNED String — the
/// HRTB-universal capture shape) + the shared record.
fn host(slot: Option<String>, record: Seen) -> impl FnOnce(&str, &str, &str) -> Option<String> {
    move |u, s, n| {
        record
            .borrow_mut()
            .push((u.to_string(), s.to_string(), n.to_string()));
        slot.clone()
    }
}

/// The IN-TEST reference — an independent model: trim+parse-or-
/// fallback then clamp (structurally distinct from the port's
/// hand-rolled digit scan).
fn ref_stored(raw: Option<&str>, fallback: i64, min: i64) -> i64 {
    match raw.and_then(|v| v.trim().parse::<i64>().ok()) {
        Some(v) => v.max(min),
        None => fallback,
    }
}

#[test]
fn unit_verbatim_numeric() {
    // S1: a stored "1200" above min reads back 1200 VERBATIM.
    assert_eq!(
        stored(host(Some("1200".to_string()), seen()), "width", 1200, 400),
        1200
    );
}

#[test]
fn unit_min_clamp_direction() {
    // S2: values BELOW min clamp UP (Math.max(value, min));
    // negatives and zero included.
    let e = || seen();
    assert_eq!(
        stored(host(Some("100".to_string()), e()), "x", 99, 400),
        400
    );
    assert_eq!(stored(host(Some("-5".to_string()), e()), "x", 99, 400), 400);
    assert_eq!(stored(host(Some("0".to_string()), e()), "x", 99, 0), 0);
    assert_eq!(
        stored(host(Some("400".to_string()), e()), "x", 99, 400),
        400
    ); // at min — verbatim
}

#[test]
fn unit_fallback_paths() {
    // S3/S4: missing (None — the null contract), non-numeric and
    // empty values answer the FALLBACK (the finite gate fails).
    let e = || seen();
    assert_eq!(stored(host(None, e()), "x", 1200, 400), 1200);
    assert_eq!(
        stored(host(Some("abc".to_string()), e()), "x", 1200, 400),
        1200
    );
    assert_eq!(stored(host(Some(String::new()), e()), "x", 1200, 400), 1200);
}

#[test]
fn unit_parseint_prefix_quirk() {
    // S5 — the parseInt base-10 PREFIX quirk (recorded, not
    // fixed): leading whitespace, optional sign, longest digit
    // run ("42abc" → 42, " 42 " → 42, "+7" → 7, "42.9" → 42);
    // no leading digits → fallback ("abc42").
    let e = || seen();
    assert_eq!(stored(host(Some("42abc".to_string()), e()), "x", 99, 0), 42);
    assert_eq!(stored(host(Some(" 42 ".to_string()), e()), "x", 99, 0), 42);
    assert_eq!(stored(host(Some("+7".to_string()), e()), "x", 99, 0), 7);
    assert_eq!(stored(host(Some("42.9".to_string()), e()), "x", 99, 0), 42);
    assert_eq!(stored(host(Some("abc42".to_string()), e()), "x", 99, 0), 99);
}

#[test]
fn unit_reference_equivalence() {
    // The port equals the IN-TEST reference (the independent
    // trim+parse model) across the matrix.
    let cases: Vec<(Option<&str>, i64)> = vec![
        (Some("1200"), 400),
        (Some("100"), 400),
        (Some("abc"), 400),
        (None, 400),
        (Some("0"), 0),
    ];
    for (raw, min) in cases {
        assert_eq!(
            stored(host(raw.map(|v| v.to_string()), seen()), "x", 1200, min),
            ref_stored(raw, 1200, min)
        );
    }
}

#[test]
fn unit_purity_x1000() {
    // P-L: 1000 reads on the same slot — byte-stable answer.
    for _ in 0..1000 {
        assert_eq!(
            stored(host(Some("900".to_string()), seen()), "x", 1200, 400),
            900
        );
    }
}

#[test]
fn security_name_forwarded_as_data() {
    // SECURITY: the `name` parameter is forwarded to the seam
    // VERBATIM as immutable data — an injection-shaped name
    // reaches the host as a string (never evaluated); the URL and
    // store id are port-owned literals (the DASHED form — probe
    // P-T2: no underscore variant).
    let record = seen();
    let r = record.clone();
    let _answer = stored(host(None, r), "a;b<%>", 1200, 400);
    let recorded = record.borrow();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].2, "a;b<%>"); // the name as DATA
    assert_eq!(recorded[0].0, "chrome://browser/");
    assert_eq!(recorded[0].1, "zen-little-window");
}
