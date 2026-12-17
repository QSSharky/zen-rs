// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `init()` —
// `src/zen/folders/ZenFolders.mjs:56` (Q1112 — size 11): the
// manager lifecycle init (the field write FIRST with the
// negation inversion + the guard + the three-init order). Pins
// from probe b155_probe.js P18–P20, P23 (Node v24
// host-language reimplementation; NOT original-code runs).
// Citation: ZenFolders.mjs:56 — the queue row Q1112 (exact
// line, no ranges). NOTE: the canonical name `init` collides
// with the mods module's flat re-export — the import is the
// MODULE PATH (zen_folder::init), the B089/B109 precedent.
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::zen_folder::init;

/// The scenario — the private-window-or-disabled flag.
#[derive(Debug)]
struct Scen {
    private_window_or_disabled: bool,
}

fn run(s: &Scen, log: &Rc<RefCell<Vec<String>>>) {
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    let l3 = Rc::clone(log);
    let l4 = Rc::clone(log);
    let l5 = Rc::clone(log);
    init(
        move || {
            l1.borrow_mut()
                .push(format!("read-private:{}", s.private_window_or_disabled));
            s.private_window_or_disabled
        },
        move |enabled| {
            l2.borrow_mut()
                .push(format!("write-folders-enabled:{enabled}"));
        },
        move || {
            l3.borrow_mut().push("init-context-menu".to_string());
        },
        move || {
            l4.borrow_mut().push("init-tabs-popup".to_string());
        },
        move || {
            l5.borrow_mut().push("init-event-listeners".to_string());
        },
    );
}

/// The effect-order reference — a different shape (the flag
/// computed inline).
fn reference(s: &Scen) -> Vec<String> {
    let mut log = Vec::new();
    log.push(format!("read-private:{}", s.private_window_or_disabled));
    let enabled = !s.private_window_or_disabled;
    log.push(format!("write-folders-enabled:{enabled}"));
    if enabled {
        log.push("init-context-menu".to_string());
        log.push("init-tabs-popup".to_string());
        log.push("init-event-listeners".to_string());
    }
    log
}

#[test]
fn unit_write_first_inversion() {
    // P18: the field write happens FIRST — even on the
    // guard-fail path (the write precedes the guard); the
    // negation INVERSION: the seam receives the NEGATED flag.
    let s = Scen {
        private_window_or_disabled: true,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    let rec = log.borrow().clone();
    assert_eq!(rec[0], "read-private:true");
    assert_eq!(rec[1], "write-folders-enabled:false");
}

#[test]
fn unit_private_zero_inits() {
    // P19: private → the guard fires → the THREE inits ZERO.
    let s = Scen {
        private_window_or_disabled: true,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    let rec = log.borrow().clone();
    assert_eq!(rec.len(), 2, "rec={rec:?}");
    assert!(!rec.iter().any(|e| e.starts_with("init-")), "rec={rec:?}");
}

#[test]
fn unit_order_verbatim() {
    // P20: the order VERBATIM — context_menu → tabs_popup →
    // event_listeners (the full pass sequence).
    let s = Scen {
        private_window_or_disabled: false,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "read-private:false".to_string(),
            "write-folders-enabled:true".to_string(),
            "init-context-menu".to_string(),
            "init-tabs-popup".to_string(),
            "init-event-listeners".to_string(),
        ]
    );
}

#[test]
fn unit_guard_pass_three_calls() {
    // The guard pass → EXACTLY three init calls (count pin).
    let s = Scen {
        private_window_or_disabled: false,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    let inits = log
        .borrow()
        .iter()
        .filter(|e| e.starts_with("init-"))
        .count();
    assert_eq!(inits, 3);
}

#[test]
fn unit_negation_exact_both_flags() {
    // The INVERSION pin on BOTH flag values — the write seam
    // receives exactly the negation.
    let s_yes = Scen {
        private_window_or_disabled: true,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s_yes, &log);
    assert!(log
        .borrow()
        .contains(&"write-folders-enabled:false".to_string()));

    let s_no = Scen {
        private_window_or_disabled: false,
    };
    let log2 = Rc::new(RefCell::new(Vec::new()));
    run(&s_no, &log2);
    assert!(log2
        .borrow()
        .contains(&"write-folders-enabled:true".to_string()));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The matrix (both flag values) against the independent
    // reference.
    for private in [false, true] {
        let s = Scen {
            private_window_or_disabled: private,
        };
        let log = Rc::new(RefCell::new(Vec::new()));
        run(&s, &log);
        assert_eq!(*log.borrow(), reference(&s), "private={private}");
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls (both flag values) — the identical record.
    let s_yes = Scen {
        private_window_or_disabled: true,
    };
    let s_no = Scen {
        private_window_or_disabled: false,
    };
    let want_yes = reference(&s_yes);
    let want_no = reference(&s_no);
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(&s_yes, &log);
        assert_eq!(*log.borrow(), want_yes, "i={i}");
        let log2 = Rc::new(RefCell::new(Vec::new()));
        run(&s_no, &log2);
        assert_eq!(*log2.borrow(), want_no, "i={i}");
    }
}

#[test]
fn unit_no_handle_arithmetic_degenerate_security() {
    // The SECURITY adaptation: init has NO handle arguments —
    // the flag integrity pin (the write seam receives EXACTLY
    // the inverted boolean — no shifted/corrupted value) stands
    // in for the opaque-handle pin (documented; the B153
    // handle-less precedent shape).
    for private in [false, true] {
        let s = Scen {
            private_window_or_disabled: private,
        };
        let log = Rc::new(RefCell::new(Vec::new()));
        run(&s, &log);
        let rec = log.borrow().clone();
        let write = rec
            .iter()
            .find(|e| e.starts_with("write-folders-enabled:"))
            .expect("the write seam always fires");
        assert_eq!(write, &format!("write-folders-enabled:{}", !private));
        // (the flag value is EXACTLY the boolean — no numeric
        // residue.)
        assert_eq!(rec.len(), reference(&s).len());
    }
}
