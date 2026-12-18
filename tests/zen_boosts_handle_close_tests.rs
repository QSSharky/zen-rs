// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `handleClose()` —
// `src/zen/boosts/ZenBoostsEditor.mjs:1722` (Q0519 — size 17, SYNC): the
// THREE-state guard `Option<bool>` (None = the data null/undefined — the
// loose `!= null` covers BOTH and NEITHER branch runs: the QUIRK;
// Some(true) = the save path — B250 DONE save_boost Q0522; Some(false) =
// the load+delete path — Q0540 DONE loadBoostFromStore + Q0510 DONE
// deleteBoost); uninit FIRST always, disableAllPickers LAST always. THIS
// SITE closes the loop of the B250 save_boost doc note — the `:1725`
// pre-check call site. Pins from probe b252_probe.js H1–H6 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::handle_close;
use std::cell::RefCell;

#[test]
fn unit_null_state_uninit_and_disable_only() {
    // H1/H1b QUIRK: the data null/undefined — the loose `!= null` guard
    // fails BOTH branches: uninit + disableAllPickers ONLY (NO save, NO
    // load, NO delete).
    let order = RefCell::new(Vec::<&str>::new());
    handle_close(
        None,
        Some("d"),
        Some("i"),
        || order.borrow_mut().push("uninit"),
        || order.borrow_mut().push("save"),
        |_, _| {
            order.borrow_mut().push("load");
            0
        },
        |_| order.borrow_mut().push("delete"),
        || order.borrow_mut().push("disableAllPickers"),
    );
    assert_eq!(*order.borrow(), vec!["uninit", "disableAllPickers"]);
}

#[test]
fn unit_changed_state_save_path() {
    // H2: the changed flag → the save path (the B250 DONE save_boost
    // Q0522 host-wired); the load/delete legs do NOT run.
    let order = RefCell::new(Vec::<&str>::new());
    handle_close(
        Some(true),
        Some("d"),
        Some("i"),
        || order.borrow_mut().push("uninit"),
        || order.borrow_mut().push("save"),
        |_, _| {
            order.borrow_mut().push("load");
            0
        },
        |_| order.borrow_mut().push("delete"),
        || order.borrow_mut().push("disableAllPickers"),
    );
    assert_eq!(*order.borrow(), vec!["uninit", "save", "disableAllPickers"]);
}

#[test]
fn unit_unchanged_state_load_delete_path() {
    // H3: the unchanged flag → the load+delete path (the Q0540 DONE
    // loadBoostFromStore with the RAW carrier members + the Q0510 DONE
    // deleteBoost); the save leg does NOT run.
    let order = RefCell::new(Vec::<String>::new());
    handle_close(
        Some(false),
        Some("dom"),
        Some("uid"),
        || order.borrow_mut().push("uninit".to_string()),
        || order.borrow_mut().push("save".to_string()),
        |domain, id| {
            order.borrow_mut().push(format!("load:{domain:?}:{id:?}"));
            42
        },
        |boost| order.borrow_mut().push(format!("delete:{boost}")),
        || order.borrow_mut().push("disableAllPickers".to_string()),
    );
    assert_eq!(
        *order.borrow(),
        vec![
            "uninit",
            "load:Some(\"dom\"):Some(\"uid\")",
            "delete:42",
            "disableAllPickers"
        ]
    );
}

#[test]
fn unit_same_handle_flows_to_delete() {
    // H6-handle: the SAME handle flows — the load leg returns the
    // sentinel; the delete leg receives EXACTLY it.
    let seen = RefCell::new(String::new());
    handle_close(
        Some(false),
        Some("d"),
        Some("i"),
        || (),
        || (),
        |_, _| 99,
        |boost| *seen.borrow_mut() = boost.to_string(),
        || (),
    );
    assert_eq!(seen.borrow().as_str(), "99");
}

#[test]
fn unit_uninit_always_first() {
    // H4: uninit runs FIRST on EVERY state.
    for state in [None, Some(true), Some(false)] {
        let order = RefCell::new(Vec::<&str>::new());
        handle_close(
            state,
            None,
            None,
            || order.borrow_mut().push("uninit"),
            || (),
            |_, _| 0,
            |_| (),
            || (),
        );
        assert_eq!(order.borrow()[0], "uninit", "state {state:?}");
    }
}

#[test]
fn unit_disable_all_pickers_always_last() {
    // H5: disableAllPickers (the Q0474 DONE port) runs LAST on EVERY state.
    for state in [None, Some(true), Some(false)] {
        let order = RefCell::new(Vec::<&str>::new());
        handle_close(
            state,
            None,
            None,
            || (),
            || (),
            |_, _| 0,
            |_| (),
            || order.borrow_mut().push("disableAllPickers"),
        );
        assert_eq!(
            order.borrow().last().copied(),
            Some("disableAllPickers"),
            "state {state:?}"
        );
    }
}

#[test]
fn unit_three_state_matrix_reference() {
    // H6: the three-state matrix matches the independent reference —
    // None → [uninit, disable]; Some(true) → [uninit, save, disable];
    // Some(false) → [uninit, load, delete, disable].
    for state in [None, Some(true), Some(false)] {
        let order = RefCell::new(Vec::<&str>::new());
        handle_close(
            state,
            None,
            None,
            || order.borrow_mut().push("uninit"),
            || order.borrow_mut().push("save"),
            |_, _| {
                order.borrow_mut().push("load");
                0
            },
            |_| order.borrow_mut().push("delete"),
            || order.borrow_mut().push("disableAllPickers"),
        );
        let expect = match state {
            None => vec!["uninit", "disableAllPickers"],
            Some(true) => vec!["uninit", "save", "disableAllPickers"],
            Some(false) => vec!["uninit", "load", "delete", "disableAllPickers"],
        };
        assert_eq!(*order.borrow(), expect, "state {state:?}");
    }
}

#[test]
fn purity_1000_three_state_matrix() {
    // Purity x1000: the leg sequence matches the independent reference
    // over the spread — stable answers, no drift.
    for i in 0..1000 {
        let state = match i % 3 {
            0 => None,
            1 => Some(true),
            _ => Some(false),
        };
        let order = RefCell::new(Vec::<&str>::new());
        handle_close(
            state,
            Some("d"),
            Some("i"),
            || order.borrow_mut().push("uninit"),
            || order.borrow_mut().push("save"),
            |_, _| {
                order.borrow_mut().push("load");
                7
            },
            |boost| {
                order
                    .borrow_mut()
                    .push(if boost == 7 { "delete7" } else { "delete!" })
            },
            || order.borrow_mut().push("disableAllPickers"),
        );
        let expect = match state {
            None => vec!["uninit", "disableAllPickers"],
            Some(true) => vec!["uninit", "save", "disableAllPickers"],
            Some(false) => vec!["uninit", "load", "delete7", "disableAllPickers"],
        };
        assert_eq!(*order.borrow(), expect, "case {i}");
    }
}
