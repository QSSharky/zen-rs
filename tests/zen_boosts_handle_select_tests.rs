// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#handleSelect()` (the leading-`#`
// private convention DROPPED, B171) —
// `src/zen/boosts/ZenSelectorComponent.sys.mjs:221` (Q0581 — size
// 18, SYNC scheduling): the UNCONDITIONAL setState(SELECTING) in
// the rAF body + the cssPath FALSY guard gating ONLY onSelect. Pins
// from probe b267_probe.js L1–L7 (Node v24 host-language
// reimplementation; NOT original-code runs). NOTE: the set_state /
// on_select seams carry a `'static` bound (they are captured into
// the Box'd rAF closure) — the log is an Rc so the seam closures
// own it.
use rewritten_rust::zen::boosts::handle_select;
use std::cell::RefCell;
use std::rc::Rc;

fn run(css_path: Option<&str>, log: &Rc<RefCell<Vec<String>>>) {
    handle_select(
        || {
            log.borrow_mut().push("getSelectionPath".to_string());
            css_path.map(|s| s.to_string())
        },
        || log.borrow_mut().push("removeHighlight".to_string()),
        || log.borrow_mut().push("resetHoverDiv".to_string()),
        |body| {
            log.borrow_mut().push("raf:schedule".to_string());
            body();
        },
        {
            let lg = Rc::clone(log);
            move |state: &str, _data: Option<u64>| {
                lg.borrow_mut().push(format!("setState:{state}"));
            }
        },
        {
            let lg = Rc::clone(log);
            move |path: &str| {
                lg.borrow_mut().push(format!("onSelect:{path}"));
            }
        },
    );
}

#[test]
fn unit_full_chain() {
    // L1: cssPath truthy → the full leg chain + the rAF body fires
    // BOTH setState(SELECTING) AND onSelect(cssPath).
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    run(Some("div > span"), &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "getSelectionPath".to_string(),
            "removeHighlight".to_string(),
            "resetHoverDiv".to_string(),
            "raf:schedule".to_string(),
            "setState:selecting".to_string(),
            "onSelect:div > span".to_string(),
        ]
    );
}

#[test]
fn unit_css_path_null() {
    // L2: cssPath null → onSelect SKIPPED; setState(SELECTING)
    // STILL FIRES (the rAF-body leg is unconditional).
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    run(None, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "getSelectionPath".to_string(),
            "removeHighlight".to_string(),
            "resetHoverDiv".to_string(),
            "raf:schedule".to_string(),
            "setState:selecting".to_string(),
        ]
    );
}

#[test]
fn unit_css_path_empty() {
    // L3: cssPath "" — ALSO falsy in JS → onSelect skipped; setState
    // fires (the empty-string guard mirrors the null guard).
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    run(Some(""), &log);
    assert_eq!(log.borrow().len(), 5);
    assert_eq!(log.borrow()[4], "setState:selecting");
}

#[test]
fn unit_leg_order() {
    // L4: the getSelectionPath / removeHighlight / resetHoverDiv
    // legs run BEFORE the rAF is scheduled; the body runs AFTER.
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    run(Some("x"), &log);
    let l = log.borrow();
    assert_eq!(l[0], "getSelectionPath");
    assert_eq!(l[1], "removeHighlight");
    assert_eq!(l[2], "resetHoverDiv");
    assert_eq!(l[3], "raf:schedule");
    assert_eq!(l[4], "setState:selecting");
}

#[test]
fn unit_body_order() {
    // L5: inside the rAF body, setState(SELECTING) runs BEFORE
    // onSelect (the source comment: «The highlight should be gone
    // before the onSelect is called»).
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    run(Some("x"), &log);
    let l = log.borrow();
    assert_eq!(l[4], "setState:selecting");
    assert_eq!(l[5], "onSelect:x");
}

#[test]
fn unit_set_state_unconditional() {
    // L6: setState(SELECTING) is UNCONDITIONAL in the rAF body —
    // it fires even when cssPath is falsy (onSelect is the ONLY
    // gated leg).
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    run(Some(""), &log);
    let l = log.borrow();
    assert!(l.contains(&"setState:selecting".to_string()));
    assert!(!l.iter().any(|e| e.starts_with("onSelect:")));
}

#[test]
fn purity_1000_matrix() {
    // L7: the cssPath matrix ×1000 against the INDEPENDENT
    // reference (the falsy predicate spelled out).
    let paths: [Option<&str>; 5] = [None, Some(""), Some("x"), Some("div"), Some("a.b > c")];
    for i in 0..1000usize {
        let p = paths[i % paths.len()];
        let log = Rc::new(RefCell::new(Vec::<String>::new()));
        run(p, &log);
        let l = log.borrow();
        assert_eq!(
            &l[..4],
            &[
                "getSelectionPath".to_string(),
                "removeHighlight".to_string(),
                "resetHoverDiv".to_string(),
                "raf:schedule".to_string(),
            ],
            "case {i}"
        );
        assert_eq!(l[4], "setState:selecting", "case {i}");
        match p {
            Some(p) if !p.is_empty() => {
                assert_eq!(l[5], format!("onSelect:{p}"), "case {i}");
                assert_eq!(l.len(), 6, "case {i}");
            }
            _ => {
                assert_eq!(l.len(), 5, "case {i}");
            }
        }
    }
}
