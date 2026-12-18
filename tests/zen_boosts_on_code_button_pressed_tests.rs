// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onCodeButtonPressed()` —
// `src/zen/boosts/ZenBoostsEditor.mjs:519` (Q0467 — size 29, SYNC
// scheduling): the prologue arithmetic + the loose-== guard + the
// rAF-deferred body (resizeTo CODE width + moveTo MINUS + the
// display legs INSIDE the body). Pins from probe b268_probe.js
// C1–C7 (Node v24 host-language reimplementation; NOT original-code
// runs). NOTE: the get_element_by_id / set_style_display /
// resize_to / move_to seams carry a `'static` bound (they are
// captured into the Box'd rAF closure) — the log is an Rc so those
// seam closures own a clone.
use rewritten_rust::zen::boosts::on_code_button_pressed;
use std::cell::RefCell;
use std::rc::Rc;

// handle mapping: zenBoostWindow → 1, zen-boost-editor-root → 2,
// zen-boost-code-editor-root → 3, anything else → 0.
fn handle_of(id: &str) -> u64 {
    match id {
        "zenBoostWindow" => 1,
        "zen-boost-editor-root" => 2,
        "zen-boost-code-editor-root" => 3,
        _ => 0,
    }
}

#[allow(clippy::too_many_arguments)]
fn run(
    code_w: f64,
    boost_w: f64,
    opener_x: f64,
    opener_w: f64,
    editor_x: f64,
    editor_y: f64,
    editor_h: f64,
    attr: Option<&str>,
    log: &Rc<RefCell<Vec<String>>>,
) {
    on_code_button_pressed(
        code_w,
        boost_w,
        opener_x,
        opener_w,
        editor_x,
        editor_y,
        editor_h,
        {
            let lg = Rc::clone(log);
            move |id| {
                lg.borrow_mut().push(format!("getElementById:{id}"));
                handle_of(id)
            }
        },
        |_, _| attr.map(String::from),
        |_, k, v| log.borrow_mut().push(format!("setAttribute:{k}:{v}")),
        |body| {
            log.borrow_mut().push("raf:schedule".to_string());
            body();
        },
        {
            let lg = Rc::clone(log);
            move |w, h| lg.borrow_mut().push(format!("resizeTo:{w}:{h}"))
        },
        {
            let lg = Rc::clone(log);
            move |x, y| lg.borrow_mut().push(format!("moveTo:{x}:{y}"))
        },
        {
            let lg = Rc::clone(log);
            move |h, d| lg.borrow_mut().push(format!("display:{h}:{d}"))
        },
    );
}

#[test]
fn unit_full_chain() {
    // C1: the full aligned chain — the guard passes (attr «boost»),
    // setAttribute «code», the rAF body: resizeTo(800, 900) +
    // moveTo(300, 50) (the MINUS sign: 500 - 200) + the TWO display
    // legs INSIDE the body.
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    run(
        800.0,
        600.0,
        0.0,
        100.0,
        500.0,
        50.0,
        900.0,
        Some("boost"),
        &log,
    );
    assert_eq!(
        *log.borrow(),
        vec![
            "getElementById:zenBoostWindow".to_string(),
            "setAttribute:editor:code".to_string(),
            "raf:schedule".to_string(),
            "resizeTo:800:900".to_string(),
            "moveTo:300:50".to_string(),
            "getElementById:zen-boost-editor-root".to_string(),
            "display:2:none".to_string(),
            "getElementById:zen-boost-code-editor-root".to_string(),
            "display:3:initial".to_string(),
        ]
    );
}

#[test]
fn unit_guard_attr_code() {
    // C2: the guard — attr «code» → the EARLY RETURN (no
    // setAttribute, no rAF).
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    run(
        800.0,
        600.0,
        0.0,
        100.0,
        500.0,
        50.0,
        900.0,
        Some("code"),
        &log,
    );
    assert_eq!(
        *log.borrow(),
        vec!["getElementById:zenBoostWindow".to_string()]
    );
}

#[test]
fn unit_not_aligned_no_move() {
    // C3: openRightAligned FALSE (0 + 10 < 10 is false — the STRICT
    // <) → NO moveTo leg.
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    run(
        800.0,
        600.0,
        0.0,
        20.0,
        10.0,
        50.0,
        900.0,
        Some("boost"),
        &log,
    );
    let l = log.borrow();
    assert!(!l.iter().any(|e| e.starts_with("moveTo:")));
    assert!(l.iter().any(|e| e == "display:2:none"));
}

#[test]
fn unit_aligned_move_minus() {
    // C4: the ALIGNED moveTo — the MINUS sign: screenX - offset
    // (500 - 200 = 300). The MIRROR of the back direction (PLUS).
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    run(
        800.0,
        600.0,
        0.0,
        100.0,
        500.0,
        50.0,
        900.0,
        Some("boost"),
        &log,
    );
    assert_eq!(log.borrow()[4], "moveTo:300:50");
}

#[test]
fn unit_leg_order() {
    // C5: the source order — getElementById → setAttribute →
    // raf:schedule → the body legs (resizeTo FIRST).
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    run(
        800.0,
        600.0,
        0.0,
        100.0,
        500.0,
        50.0,
        900.0,
        Some("boost"),
        &log,
    );
    let l = log.borrow();
    assert_eq!(l[0], "getElementById:zenBoostWindow");
    assert_eq!(l[1], "setAttribute:editor:code");
    assert_eq!(l[2], "raf:schedule");
    assert_eq!(l[3], "resizeTo:800:900");
}

#[test]
fn unit_offset_arithmetic() {
    // C6: the offset arithmetic witness — offset = 1000 - 250 =
    // 750; resizeTo gets the CODE width (1000); moveTo(5000 - 750
    // = 4250, 50).
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    run(
        1000.0,
        250.0,
        0.0,
        100.0,
        5000.0,
        50.0,
        900.0,
        Some("boost"),
        &log,
    );
    let l = log.borrow();
    assert_eq!(l[3], "resizeTo:1000:900");
    assert_eq!(l[4], "moveTo:4250:50");
}

#[test]
fn purity_1000_matrix() {
    // C7: the guard × aligned matrix ×1000 against the INDEPENDENT
    // reference (the strict-< boundary: equality → NOT aligned).
    let attrs: [Option<&str>; 4] = [Some("code"), Some("boost"), Some(""), None];
    for i in 0..1000usize {
        let attr = attrs[i % attrs.len()];
        let aligned = i % 3 != 0;
        let opener_w = if aligned { 100.0 } else { 20.0 };
        let editor_x = if aligned { 500.0 } else { 10.0 };
        let log = Rc::new(RefCell::new(Vec::<String>::new()));
        run(
            800.0, 600.0, 0.0, opener_w, editor_x, 50.0, 900.0, attr, &log,
        );
        let l = log.borrow();
        if attr == Some("code") {
            assert_eq!(
                *l,
                vec!["getElementById:zenBoostWindow".to_string()],
                "case {i}"
            );
        } else {
            assert_eq!(l[1], "setAttribute:editor:code", "case {i}");
            assert_eq!(l[2], "raf:schedule", "case {i}");
            let has_move = l.iter().any(|e| e.starts_with("moveTo:"));
            assert_eq!(has_move, aligned, "aligned {aligned} case {i}");
            assert_eq!(l[l.len() - 3], "display:2:none", "case {i}");
            assert_eq!(l[l.len() - 1], "display:3:initial", "case {i}");
        }
    }
    // The strict-< boundary witness: 0 + 10 < 10 → false.
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    run(
        800.0,
        600.0,
        0.0,
        20.0,
        10.0,
        50.0,
        900.0,
        Some("boost"),
        &log,
    );
    assert!(!log.borrow().iter().any(|e| e.starts_with("moveTo:")));
}
