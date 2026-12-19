// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#updateMountedSections()` —
// `src/zen/library/ZenLibrary.mjs:1097-1112` (Q1392 — size 15):
// the mounted-section visibility sync. Citation:
// ZenLibrary.mjs:1097 — the queue row Q1392 (own line, exact,
// no range). Pins from probe b377_probe.js (38/38 — Node v24
// host-language reimplementation). The children list + dataset
// read ride the host seams; the «showing» literal is IN the
// port (B115) and rides the seams.
use rewritten_rust::zen::library::library_ops::update_mounted_sections;
use std::cell::RefCell;

// --- >= 7 tests ---------------------------------------------------------

#[test]
fn unit_empty_no_legs() {
    // M1: empty children — NO legs.
    let fired = RefCell::new(0usize);
    {
        let fired = &fired;
        update_mounted_sections(
            "tab",
            &[],
            |_| None,
            |_, _| {
                *fired.borrow_mut() += 1;
                true
            },
            |_, _| *fired.borrow_mut() += 1,
            |_, _, _| *fired.borrow_mut() += 1,
            |_| *fired.borrow_mut() += 1,
            |_| *fired.borrow_mut() += 1,
        );
    }
    assert_eq!(*fired.borrow(), 0);
}

#[test]
fn unit_match_was_true_no_hook() {
    // M2: match + wasShowing true — showing true: hidden
    // false, toggle true, NO change → NO hook.
    let args: RefCell<Vec<(u64, bool, bool)>> = RefCell::new(Vec::new());
    let hook = RefCell::new(0usize);
    {
        let args = &args;
        let hook = &hook;
        update_mounted_sections(
            "tab",
            &[1],
            |_| Some("tab".to_string()),
            |_, _| true,
            |s, h| args.borrow_mut().push((s, h, false)),
            |s, _, v| {
                args.borrow_mut().push((s, false, v));
            },
            |_| *hook.borrow_mut() += 1,
            |_| *hook.borrow_mut() += 1,
        );
    }
    // hidden(false) + toggle(true) — encoded as (s, h, v) with
    // the third slot marking the leg.
    assert_eq!(*args.borrow(), vec![(1u64, false, false), (1, false, true)]);
    assert_eq!(*hook.borrow(), 0);
}

#[test]
fn unit_match_was_false_shown() {
    // M3: match + wasShowing false — the change leg → onShown.
    let hooks: RefCell<Vec<(u64, bool)>> = RefCell::new(Vec::new());
    {
        let hooks = &hooks;
        update_mounted_sections(
            "tab",
            &[1],
            |_| Some("tab".to_string()),
            |_, _| false,
            |_, _| {},
            |_, _, _| {},
            |s| hooks.borrow_mut().push((s, true)),
            |s| hooks.borrow_mut().push((s, false)),
        );
    }
    assert_eq!(*hooks.borrow(), vec![(1u64, true)]);
}

#[test]
fn unit_mismatch_was_false_no_hook() {
    // M4: mismatch + wasShowing false — showing false: hidden
    // true, toggle false, NO change → NO hook.
    let args: RefCell<Vec<(u64, bool, bool)>> = RefCell::new(Vec::new());
    let hook = RefCell::new(0usize);
    {
        let args = &args;
        let hook = &hook;
        update_mounted_sections(
            "other",
            &[1],
            |_| Some("tab".to_string()),
            |_, _| false,
            |s, h| args.borrow_mut().push((s, h, false)),
            |s, _, v| {
                args.borrow_mut().push((s, false, v));
            },
            |_| *hook.borrow_mut() += 1,
            |_| *hook.borrow_mut() += 1,
        );
    }
    assert_eq!(*args.borrow(), vec![(1u64, true, false), (1, false, false)]);
    assert_eq!(*hook.borrow(), 0);
}

#[test]
fn unit_mismatch_was_true_hidden() {
    // M5: mismatch + wasShowing true — the change leg →
    // onHidden.
    let hooks: RefCell<Vec<(u64, bool)>> = RefCell::new(Vec::new());
    {
        let hooks = &hooks;
        update_mounted_sections(
            "other",
            &[1],
            |_| Some("tab".to_string()),
            |_, _| true,
            |_, _| {},
            |_, _, _| {},
            |s| hooks.borrow_mut().push((s, true)),
            |s| hooks.borrow_mut().push((s, false)),
        );
    }
    assert_eq!(*hooks.borrow(), vec![(1u64, false)]);
}

#[test]
fn unit_undefined_skip() {
    // M6: dataset undefined (None) — SKIP (continue — NO legs
    // for that section; the neighbours still run).
    let args: RefCell<Vec<u64>> = RefCell::new(Vec::new());
    {
        let args = &args;
        update_mounted_sections(
            "tab",
            &[1, 2],
            |s| {
                if s == 2 {
                    Some("tab".to_string())
                } else {
                    None
                }
            },
            |_, _| true,
            |s, _| args.borrow_mut().push(s),
            |_, _, _| {},
            |_| {},
            |_| {},
        );
    }
    assert_eq!(*args.borrow(), vec![2u64]);
}

#[test]
fn unit_empty_skip() {
    // M7: dataset "" — the TRUTHINESS skip ("" is falsy →
    // continue — THE quirk: NOT the Q1391 match leg).
    let fired = RefCell::new(0usize);
    {
        let fired = &fired;
        update_mounted_sections(
            "",
            &[1],
            |_| Some(String::new()),
            |_, _| {
                *fired.borrow_mut() += 1;
                true
            },
            |_, _| *fired.borrow_mut() += 1,
            |_, _, _| *fired.borrow_mut() += 1,
            |_| *fired.borrow_mut() += 1,
            |_| *fired.borrow_mut() += 1,
        );
    }
    assert_eq!(*fired.borrow(), 0);
}

#[test]
fn unit_showing_literal() {
    // M8: the «showing» literal rides VERBATIM into has_showing
    // AND toggle_showing (B115 — literal IN port).
    let attrs: RefCell<Vec<String>> = RefCell::new(Vec::new());
    {
        let attrs = &attrs;
        update_mounted_sections(
            "tab",
            &[1],
            |_| Some("tab".to_string()),
            |_, a| {
                attrs.borrow_mut().push(a.to_string());
                true
            },
            |_, _| {},
            |_, a, _| attrs.borrow_mut().push(a.to_string()),
            |_| {},
            |_| {},
        );
    }
    assert_eq!(
        *attrs.borrow(),
        vec!["showing".to_string(), "showing".to_string()]
    );
}

#[test]
fn unit_order() {
    // M9: per-section order — was → hidden → toggle → hook
    // (JS :1104-1110 statement order).
    let order: RefCell<Vec<usize>> = RefCell::new(Vec::new());
    {
        let order = &order;
        update_mounted_sections(
            "tab",
            &[1],
            |_| Some("tab".to_string()),
            |_, _| {
                order.borrow_mut().push(1);
                false
            },
            |_, _| order.borrow_mut().push(2),
            |_, _, _| order.borrow_mut().push(3),
            |_| order.borrow_mut().push(4),
            |_| {},
        );
    }
    assert_eq!(*order.borrow(), vec![1, 2, 3, 4]);
}

#[test]
fn unit_interleave() {
    // M10: two sections — the legs INTERLEAVE per section (s1
    // full THEN s2 — the loop shape, not column-wise).
    let order: RefCell<Vec<usize>> = RefCell::new(Vec::new());
    {
        let order = &order;
        update_mounted_sections(
            "tab",
            &[1, 2],
            |_| Some("tab".to_string()),
            |_, _| {
                order.borrow_mut().push(1);
                true
            },
            |_, _| order.borrow_mut().push(2),
            |_, _, _| order.borrow_mut().push(3),
            |_| {},
            |_| {},
        );
    }
    assert_eq!(*order.borrow(), vec![1, 2, 3, 1, 2, 3]);
}

#[test]
fn unit_hook_only_on_change() {
    // M2/M4 chain: the hook fires ONLY when showing !==
    // wasShowing (the three equal/unequal combos in one run).
    let hooks: RefCell<Vec<(u64, bool)>> = RefCell::new(Vec::new());
    {
        let hooks = &hooks;
        // s1: match + was-true (no change); s2: match +
        // was-false (change → shown); s3: mismatch +
        // was-true (change → hidden).
        update_mounted_sections(
            "tab",
            &[1, 2, 3],
            |s| {
                if s == 3 {
                    Some("other".to_string())
                } else {
                    Some("tab".to_string())
                }
            },
            |s, _| s != 2,
            |_, _| {},
            |_, _, _| {},
            |s| hooks.borrow_mut().push((s, true)),
            |s| hooks.borrow_mut().push((s, false)),
        );
    }
    assert_eq!(*hooks.borrow(), vec![(2u64, true), (3, false)]);
}
