// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onCodeBackButtonPressed()` —
// `src/zen/boosts/ZenBoostsEditor.mjs:570` (Q0469 — size 32, SYNC
// scheduling): the MIRROR of the forward direction — the display
// legs SYNCHRONOUSLY before the flush + the resizeTo BOOST width +
// the moveTo PLUS sign + the disableAllPickers tail. Pins from
// probe b268_probe.js B1–B7 (Node v24 host-language
// reimplementation; NOT original-code runs). NOTE: the resize_to /
// move_to seams carry a `'static` bound (captured into the Box'd
// promiseDocumentFlushed closure) — those closures own an Rc clone
// of the log; the synchronous seams capture the &Rc directly. The
// get_element_by_id seam logs EVERY lookup (the window guard lookup
// + the two root lookups), so the display legs carry an
// interleaved getElementById entry.
use rewritten_rust::zen::boosts::on_code_back_button_pressed;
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
    on_code_back_button_pressed(
        code_w,
        boost_w,
        opener_x,
        opener_w,
        editor_x,
        editor_y,
        editor_h,
        |id| {
            log.borrow_mut().push(format!("getElementById:{id}"));
            handle_of(id)
        },
        |_, _| attr.map(String::from),
        |_, k, v| log.borrow_mut().push(format!("setAttribute:{k}:{v}")),
        |h, d| log.borrow_mut().push(format!("display:{h}:{d}")),
        |body| {
            log.borrow_mut().push("flush:schedule".to_string());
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
        || log.borrow_mut().push("disableAllPickers".to_string()),
    );
}

#[test]
fn unit_full_chain() {
    // B1: the full aligned chain — the guard passes (attr «code»),
    // setAttribute «boost», the TWO display legs SYNCHRONOUSLY
    // («flex»/«none», each preceded by its root lookup), the flush
    // body: resizeTo(600, 900) (BOOST width) + moveTo(700, 50) (the
    // PLUS sign: 500 + 200), the disableAllPickers tail LAST.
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
        vec![
            "getElementById:zenBoostWindow".to_string(),
            "setAttribute:editor:boost".to_string(),
            "getElementById:zen-boost-editor-root".to_string(),
            "display:2:flex".to_string(),
            "getElementById:zen-boost-code-editor-root".to_string(),
            "display:3:none".to_string(),
            "flush:schedule".to_string(),
            "resizeTo:600:900".to_string(),
            "moveTo:700:50".to_string(),
            "disableAllPickers".to_string(),
        ]
    );
}

#[test]
fn unit_guard_attr_boost() {
    // B2: the guard — attr «boost» → the EARLY RETURN (no
    // setAttribute, no display legs, no flush).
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
        vec!["getElementById:zenBoostWindow".to_string()]
    );
}

#[test]
fn unit_display_sync_before_flush() {
    // B3: the MIRROR contrast — the display legs fire BEFORE the
    // flush is even scheduled (the forward direction runs them
    // INSIDE the rAF body).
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
    let l = log.borrow();
    assert_eq!(l[3], "display:2:flex");
    assert_eq!(l[5], "display:3:none");
    assert_eq!(l[6], "flush:schedule");
}

#[test]
fn unit_aligned_move_plus() {
    // B4: the ALIGNED moveTo — the PLUS sign: screenX + offset
    // (500 + 200 = 700). The MIRROR of the forward direction
    // (MINUS).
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
    assert_eq!(log.borrow()[8], "moveTo:700:50");
}

#[test]
fn unit_disable_last() {
    // B5: disableAllPickers is the LAST leg — AFTER the flush
    // scheduling (the source comment «Disable picker mode»).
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
    let l = log.borrow();
    assert_eq!(l[l.len() - 1], "disableAllPickers");
    assert_eq!(l.iter().position(|e| e == "flush:schedule"), Some(6));
}

#[test]
fn unit_resize_boost_width() {
    // B6: resizeTo gets the BOOST width (250) — the MIRROR of the
    // forward direction (CODE width).
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    run(
        1000.0,
        250.0,
        0.0,
        100.0,
        5000.0,
        50.0,
        900.0,
        Some("code"),
        &log,
    );
    assert_eq!(log.borrow()[7], "resizeTo:250:900");
}

#[test]
fn purity_1000_matrix() {
    // B7: the guard matrix ×1000 against the INDEPENDENT reference
    // (the mirror invariants: display legs sync + boost width +
    // plus sign + disable last).
    let attrs: [Option<&str>; 4] = [Some("boost"), Some("code"), Some(""), None];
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
        if attr == Some("boost") {
            assert_eq!(
                *l,
                vec!["getElementById:zenBoostWindow".to_string()],
                "case {i}"
            );
        } else {
            assert_eq!(l[1], "setAttribute:editor:boost", "case {i}");
            assert_eq!(l[3], "display:2:flex", "case {i}");
            assert_eq!(l[5], "display:3:none", "case {i}");
            assert_eq!(l[6], "flush:schedule", "case {i}");
            let has_move = l.iter().any(|e| e.starts_with("moveTo:"));
            assert_eq!(has_move, aligned, "aligned {aligned} case {i}");
            assert_eq!(l[l.len() - 1], "disableAllPickers", "case {i}");
        }
    }
}
