// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get windowSize()` —
// `src/zen/little-window/ZenLittleWindow.sys.mjs:34`
// (Q1771): the little-window size getter — the pair (width,
// height) from the xulStore with fallbacks 1200/800 and mins
// 400/300. Citation: ZenLittleWindow.sys.mjs:34 — the queue row
// Q1771 (own line, exact, no range). Siblings (name-only — the
// B169 audit lesson): the `stored` reader closure (Q1772 — its
// own binary) and the `rememberWindowSize` writer (Q1773 — its
// own binary). Pins from probe b178_probe.js W1-W5/P-L/P-T2
// (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::little_window::chrome::window_size;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// The host model — the shared slot map (Rc — the clones SHARE
/// the one map; the B176/B177 recording pattern).
type Slots = Rc<RefCell<HashMap<String, String>>>;

fn slots() -> Slots {
    Rc::new(RefCell::new(HashMap::new()))
}

/// The seam closure — reads the shared map directly (owned Rc
/// capture — the HRTB-universal shape).
fn seamer(s: Slots) -> impl Fn(&str, &str, &str) -> Option<String> {
    move |_u: &str, _st: &str, n: &str| s.borrow().get(n).cloned()
}

/// The IN-TEST reference — an independent model of the pair read:
/// trim+parse-or-fallback then clamp (structurally distinct code
/// path from the port's hand-rolled digit scan).
fn ref_window_size(s: &Slots) -> (i64, i64) {
    fn read(s: &Slots, name: &str, fallback: i64, min: i64) -> i64 {
        match s
            .borrow()
            .get(name)
            .and_then(|v| v.trim().parse::<i64>().ok())
        {
            Some(v) => v.max(min),
            None => fallback,
        }
    }
    (read(s, "width", 1200, 400), read(s, "height", 800, 300))
}

#[test]
fn unit_both_missing_answer_fallbacks() {
    // W1: an EMPTY store reads the port-owned fallbacks 1200/800.
    let s = slots();
    assert_eq!(window_size(seamer(s)), (1200, 800));
}

#[test]
fn unit_verbatim_above_min() {
    // W2: stored values ABOVE their mins read back VERBATIM.
    let s = slots();
    s.borrow_mut()
        .insert("width".to_string(), "2000".to_string());
    s.borrow_mut()
        .insert("height".to_string(), "1000".to_string());
    assert_eq!(window_size(seamer(s)), (2000, 1000));
}

#[test]
fn unit_clamp_up_to_mins() {
    // W3: values BELOW their mins clamp UP (Math.max(value, min)
    // — the clamp direction): 100 → 400 (width), 100 → 300
    // (height).
    let s = slots();
    s.borrow_mut()
        .insert("width".to_string(), "100".to_string());
    s.borrow_mut()
        .insert("height".to_string(), "100".to_string());
    assert_eq!(window_size(seamer(s)), (400, 300));
}

#[test]
fn unit_per_field_independence_width_first() {
    // W4+W5: per-field independence AND the tuple order — width
    // FIRST (the object-literal key order), height second.
    let s = slots();
    s.borrow_mut()
        .insert("width".to_string(), "100".to_string());
    s.borrow_mut()
        .insert("height".to_string(), "2000".to_string());
    let pair = window_size(seamer(s));
    assert_eq!(pair, (400, 2000));
    assert_eq!(pair.0, 400); // width at position 0
    assert_eq!(pair.1, 2000); // height at position 1
}

#[test]
fn unit_reference_equivalence() {
    // The port equals the IN-TEST reference (the independent
    // trim+parse model) across the matrix.
    let cases: Vec<(&str, &str)> = vec![
        ("2000", "1000"),
        ("100", "100"),
        ("100", "2000"),
        ("abc", "800"),
    ];
    for (w, h) in cases {
        let s = slots();
        s.borrow_mut().insert("width".to_string(), w.to_string());
        s.borrow_mut().insert("height".to_string(), h.to_string());
        assert_eq!(window_size(seamer(s.clone())), ref_window_size(&s));
    }
}

#[test]
fn unit_purity_x1000() {
    // P-L: 1000 reads on the same store — byte-stable pair.
    let s = slots();
    s.borrow_mut()
        .insert("width".to_string(), "1500".to_string());
    for _ in 0..1000 {
        assert_eq!(window_size(seamer(s.clone())), (1500, 800));
    }
}

#[test]
fn security_seam_args_recorded() {
    // SECURITY: the port forwards ONLY port-owned literals to the
    // seam — the URL «chrome://browser/», the DASHED store id
    // «zen-little-window» (the underscore variant is NOT used —
    // probe P-T2) and the names "width"/"height". The seam
    // receives immutable strings only; no injection-shaped input
    // is even expressible.
    let seen = Rc::new(RefCell::new(Vec::new()));
    let v = seen.clone();
    let _pair = window_size(move |_u: &str, st: &str, n: &str| {
        v.borrow_mut()
            .push((_u.to_string(), st.to_string(), n.to_string()));
        None
    });
    let recorded = seen.borrow();
    assert_eq!(recorded.len(), 2);
    assert_eq!(
        recorded[0],
        (
            "chrome://browser/".to_string(),
            "zen-little-window".to_string(),
            "width".to_string()
        )
    );
    assert_eq!(
        recorded[1],
        (
            "chrome://browser/".to_string(),
            "zen-little-window".to_string(),
            "height".to_string()
        )
    );
    assert!(!recorded[0].1.contains('_'));
}
