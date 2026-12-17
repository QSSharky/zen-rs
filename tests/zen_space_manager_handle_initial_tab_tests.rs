// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `handleInitialTab(tab, isEmpty)` —
// `src/zen/spaces/ZenSpaceManager.mjs:1175` (Q2689): the
// initial-tab marking (disjunction guard + the isEmpty/else legs
// with the _veryPossiblyEmpty quirk). Pins from probe b125_probe.js
// P5/P6/P7 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::spaces::handle_initial_tab;

#[test]
fn unit_guard_testing_enabled() {
    // P5a: gZenUIManager.testingEnabled — the early return, NO
    // leg fires.
    let fired = std::cell::Cell::new(false);
    handle_initial_tab(
        1,
        false,
        true,
        true,
        |_| fired.set(true),
        |_| fired.set(true),
        |_| fired.set(true),
        |_, _| fired.set(true),
    );
    assert!(!fired.get());
}

#[test]
fn unit_guard_workspace_disabled() {
    // P5b: !this.workspaceEnabled — the early return (the Q2677
    // leg false).
    let fired = std::cell::Cell::new(false);
    handle_initial_tab(
        1,
        false,
        false,
        false,
        |_| fired.set(true),
        |_| fired.set(true),
        |_| fired.set(true),
        |_, _| fired.set(true),
    );
    assert!(!fired.get());
}

#[test]
fn unit_guard_disjunction() {
    // The guard is a DISJUNCTION: either leg alone returns.
    let fired = std::cell::Cell::new(false);
    handle_initial_tab(
        1,
        true,
        true,
        false,
        |_| fired.set(true),
        |_| fired.set(true),
        |_| fired.set(true),
        |_, _| fired.set(true),
    );
    assert!(!fired.get());
    handle_initial_tab(
        1,
        false,
        false,
        false,
        |_| fired.set(true),
        |_| fired.set(true),
        |_| fired.set(true),
        |_, _| fired.set(true),
    );
    assert!(!fired.get());
    // Both gates pass — the legs fire.
    handle_initial_tab(
        1,
        false,
        false,
        true,
        |_| fired.set(true),
        |_| fired.set(true),
        |_| fired.set(true),
        |_, _| fired.set(true),
    );
    assert!(fired.get());
}

#[test]
fn unit_empty_leg() {
    // P5c: isEmpty — _markedForReplacement = true +
    // _tabToRemoveForEmpty = tab; the else-leg seams stay silent.
    let marked = std::cell::Cell::new(false);
    let to_remove = std::cell::Cell::new(false);
    let initial = std::cell::Cell::new(false);
    let vpe = std::cell::Cell::new(false);
    handle_initial_tab(
        42,
        true,
        false,
        true,
        |t| {
            assert_eq!(t, 42);
            marked.set(true);
        },
        |t| {
            assert_eq!(t, 42);
            to_remove.set(true);
        },
        |_| initial.set(true),
        |_, _| vpe.set(true),
    );
    assert!(marked.get());
    assert!(to_remove.get());
    assert!(!initial.get());
    assert!(!vpe.get());
}

#[test]
fn unit_non_empty_leg() {
    // P5d: the else leg — _initialTab = tab +
    // _veryPossiblyEmpty = falsy isEmpty; the empty-leg seams
    // stay silent.
    let marked = std::cell::Cell::new(false);
    let to_remove = std::cell::Cell::new(false);
    let mut initial = 0;
    let mut vpe_value = true;
    handle_initial_tab(
        7,
        false,
        false,
        true,
        |_| marked.set(true),
        |_| to_remove.set(true),
        |t| initial = t,
        |_, v| vpe_value = v,
    );
    assert!(!marked.get());
    assert!(!to_remove.get());
    assert_eq!(initial, 7);
    // THE QUIRK: the field receives the falsy isEmpty — false.
    assert!(!vpe_value);
}

#[test]
fn unit_empty_leg_order() {
    // The empty leg fires mark_for_replacement BEFORE
    // set_tab_to_remove_for_empty (the original's statement order).
    let order = std::cell::RefCell::new(Vec::new());
    handle_initial_tab(
        1,
        true,
        false,
        true,
        |_| order.borrow_mut().push("marked"),
        |_| order.borrow_mut().push("to_remove"),
        |_| order.borrow_mut().push("initial"),
        |_, _| order.borrow_mut().push("vpe"),
    );
    assert_eq!(
        *order.borrow(),
        vec!["marked".to_string(), "to_remove".to_string()]
    );
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference (ZenSpaceManager.mjs:1176-1185): the
    // effect list built with a match instead of if/else.
    let reference = |is_empty: bool, te: bool, we: bool| -> Vec<(&'static str, bool)> {
        if te || !we {
            return Vec::new();
        }
        match is_empty {
            true => vec![
                ("marked_for_replacement", true),
                ("tab_to_remove_for_empty", true),
            ],
            false => vec![("initial_tab", true), ("very_possibly_empty", false)],
        }
    };
    for is_empty in [false, true] {
        for te in [false, true] {
            for we in [false, true] {
                let got = std::cell::RefCell::new(Vec::new());
                handle_initial_tab(
                    1,
                    is_empty,
                    te,
                    we,
                    |_| got.borrow_mut().push(("marked_for_replacement", true)),
                    |_| got.borrow_mut().push(("tab_to_remove_for_empty", true)),
                    |_| got.borrow_mut().push(("initial_tab", true)),
                    |_, v| got.borrow_mut().push(("very_possibly_empty", v)),
                );
                assert_eq!(
                    *got.borrow(),
                    reference(is_empty, te, we),
                    "ie={is_empty} te={te} we={we}"
                );
            }
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P7: 1000 calls — the identical effect list each time.
    for i in 0..1000 {
        let is_empty = i % 2 == 0;
        let te = i % 7 == 0;
        let we = i % 3 != 0;
        let got = std::cell::RefCell::new(Vec::new());
        handle_initial_tab(
            1,
            is_empty,
            te,
            we,
            |_| got.borrow_mut().push("marked"),
            |_| got.borrow_mut().push("to_remove"),
            |_| got.borrow_mut().push("initial"),
            |_, v| {
                got.borrow_mut()
                    .push(if v { "vpe-true" } else { "vpe-false" })
            },
        );
        let expected: Vec<&str> = if te || !we {
            Vec::new()
        } else if is_empty {
            vec!["marked", "to_remove"]
        } else {
            vec!["initial", "vpe-false"]
        };
        assert_eq!(*got.borrow(), expected, "i={i}");
    }
}

#[test]
fn security_no_surface() {
    // The tab handle is inert data; the guards are pure bools —
    // no interpretation surface (extreme handles included).
    for tab in [u64::MAX, u64::MIN, 1] {
        let fired = std::cell::Cell::new(false);
        handle_initial_tab(
            tab,
            false,
            false,
            true,
            |_| {},
            |_| {},
            |_| fired.set(true),
            |_, _| {},
        );
        assert!(fired.get(), "tab={tab}");
    }
}

#[test]
fn family_link_q2677() {
    // P6c: the workspace_enabled guard leg mirrors the Q2677 B122
    // sibling (the getter's fact `shouldHaveWorkspaces &&
    // !window.closed` feeds handleInitialTab's guard as its
    // workspace_enabled input); P6d: the cleanup row (:1014 —
    // separate line) deletes the fields this port stores.
    use rewritten_rust::zen::spaces::workspace_enabled;
    // The getter's fact with workspaces enabled — the guard passes.
    let we = workspace_enabled(true, false);
    assert!(we);
    let fired = std::cell::Cell::new(false);
    handle_initial_tab(
        1,
        false,
        false,
        we,
        |_| {},
        |_| {},
        |_| fired.set(true),
        |_, _| {},
    );
    assert!(fired.get());
    // The getter's fact with the window closed — the guard returns.
    let we_off = workspace_enabled(true, true);
    assert!(!we_off);
    let fired2 = std::cell::Cell::new(false);
    handle_initial_tab(
        1,
        false,
        false,
        we_off,
        |_| fired2.set(true),
        |_| fired2.set(true),
        |_| fired2.set(true),
        |_, _| fired2.set(true),
    );
    assert!(!fired2.get());
}
