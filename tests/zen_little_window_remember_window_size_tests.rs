// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `rememberWindowSize({ width, height })`
// — `src/zen/little-window/ZenLittleWindow.sys.mjs:56`
// (Q1773): writes BOTH dimensions via String(Math.round(value))
// in width→height order; NO return value.
// Citation: ZenLittleWindow.sys.mjs:56 — the queue row Q1773
// (own line, exact, no range). Siblings (name-only — the B169
// audit lesson): the `windowSize` getter (Q1771 — its own binary)
// and the `stored` reader closure (Q1772 — its own binary).
// Pins from probe b178_probe.js R1-R5/P-L/P-T2 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::little_window::chrome::remember_window_size;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// The host model — the shared slot map (Rc — the clones SHARE
/// the one map; the B176/B177 recording pattern).
type Slots = Rc<RefCell<HashMap<String, String>>>;

fn slots() -> Slots {
    Rc::new(RefCell::new(HashMap::new()))
}

/// The seam — writes into the shared map.
fn host(slots: Slots) -> impl Fn(&str, &str, &str, &str) {
    move |u, s, n, v| {
        slots.borrow_mut().insert(n.to_string(), v.to_string());
        let _ = (u, s);
    }
}

#[test]
fn unit_two_writes_width_first_order() {
    // R1: TWO setValue calls — the loop order width then height;
    // the values are the integer strings "2000"/"1000".
    let s = slots();
    let order = Rc::new(RefCell::new(Vec::new()));
    let o = order.clone();
    let inner = host(s.clone());
    let recording = move |u: &str, st: &str, n: &str, v: &str| {
        o.borrow_mut().push(n.to_string());
        inner(u, st, n, v);
    };
    remember_window_size(&recording, 2000.0, 1000.0);
    assert_eq!(
        *order.borrow(),
        vec!["width".to_string(), "height".to_string()]
    );
    let map = s.borrow();
    assert_eq!(map.get("width").map(|x| x.as_str()), Some("2000"));
    assert_eq!(map.get("height").map(|x| x.as_str()), Some("1000"));
}

#[test]
fn unit_round_half_up_exact_literals() {
    // R2 — the Math.round HALF-UP (toward +∞) EDGES as EXACT
    // literals: 42.4→"42", 42.5→"43", 42.6→"43", -2.5→"-2"
    // (the ASYMMETRY), -0.5→"0" (String(-0)), 0.5→"1",
    // 1000→"1000" (no decimal point).
    let cases: Vec<(f64, &str)> = vec![
        (42.4, "42"),
        (42.5, "43"),
        (42.6, "43"),
        (-2.5, "-2"),
        (-0.5, "0"),
        (0.5, "1"),
        (1000.0, "1000"),
    ];
    for (value, want) in cases {
        let s = slots();
        remember_window_size(&host(s.clone()), value, 0.0);
        let got = s.borrow().get("width").cloned().unwrap();
        assert_eq!(got, want);
    }
}

#[test]
fn unit_no_return_value() {
    // R3: the JS expression evaluates to undefined — the port
    // returns `()` (the type-level pin).
    let r: () = remember_window_size(&|_u, _s, _n, _v| {}, 1.0, 2.0);
    let _ = r;
}

#[test]
fn unit_seam_literals_verbatim() {
    // P-T2: the seam receives the URL «chrome://browser/» and the
    // DASHED store id «zen-little-window» VERBATIM (the underscore
    // variant is NOT used).
    let record = Rc::new(RefCell::new(Vec::new()));
    let r = record.clone();
    let recording = move |u: &str, st: &str, _n: &str, _v: &str| {
        r.borrow_mut().push((u.to_string(), st.to_string()));
    };
    remember_window_size(&recording, 1200.0, 800.0);
    let recorded = record.borrow();
    assert_eq!(recorded.len(), 2);
    for (url, store_id) in recorded.iter() {
        assert_eq!(url, "chrome://browser/");
        assert_eq!(store_id, "zen-little-window");
        assert!(!store_id.contains('_'));
    }
}

#[test]
fn unit_roundtrip_remember_then_read() {
    // R5 (family): after the write, the Q1771 getter direction
    // answers the remembered pair through a common host slot
    // (full-path sibling call — the B173/B175 precedent).
    let s = slots();
    remember_window_size(&host(s.clone()), 2000.0, 1000.0);
    let answer = rewritten_rust::zen::little_window::chrome::window_size(
        move |_u: &str, _st: &str, n: &str| s.borrow().get(n).cloned(),
    );
    assert_eq!(answer, (2000, 1000));
}

#[test]
fn unit_purity_x1000_idempotent() {
    // P-L: 1000 repeated writes — idempotent (the values are the
    // SAME literals every time; the final slots stay stable).
    let s = slots();
    for _ in 0..1000 {
        remember_window_size(&host(s.clone()), 1500.0, 900.0);
    }
    let map = s.borrow();
    assert_eq!(map.get("width").map(|x| x.as_str()), Some("1500"));
    assert_eq!(map.get("height").map(|x| x.as_str()), Some("900"));
}

#[test]
fn security_names_are_port_owned() {
    // SECURITY: the dimension names are PORT-OWNED literals
    // ("width"/"height") — an injection-shaped name is not even
    // expressible (the dimensions are f64 numbers, not strings);
    // every recorded value is a numeric string (digits/minus
    // only — the String(Math.round) contract).
    let record = Rc::new(RefCell::new(Vec::new()));
    let r = record.clone();
    let recording = move |_u: &str, _st: &str, n: &str, v: &str| {
        r.borrow_mut().push((n.to_string(), v.to_string()));
    };
    remember_window_size(&recording, 42.5, -2.5);
    let recorded = record.borrow();
    assert_eq!(recorded.len(), 2);
    for (name, value) in recorded.iter() {
        assert!(name == "width" || name == "height");
        assert!(value.chars().all(|c| c.is_ascii_digit() || c == '-'));
    }
    assert_eq!(recorded[0].1, "43"); // 42.5 → half-up
    assert_eq!(recorded[1].1, "-2"); // -2.5 → asymmetric
}
