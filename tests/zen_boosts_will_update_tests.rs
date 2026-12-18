// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: the Lit `willUpdate(changedProperties)`
// hook — `src/zen/boosts/ZenZapBar.mjs:37` (queue row Q0611 — own line,
// exact, no range; size 7): the single `has("entries")` guard + the
// fixed three-leg body. Pins from probe b246_probe.js W1–W4 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::{will_update, ZapBarState};
use std::cell::RefCell;

/// Independent test reference for the original body
/// (ZenZapBar.mjs:37-43): the guard + the three legs in source order.
fn reference_will_update(
    has_entries: bool,
    entries_len: usize,
    hovered_index_before: i64,
    log: &RefCell<Vec<String>>,
) -> i64 {
    let mut hovered = hovered_index_before;
    if has_entries {
        log.borrow_mut()
            .push(format!("toggle|empty|{}", entries_len == 0));
        hovered = -1;
        log.borrow_mut().push("updateTooltips".to_string());
    }
    hovered
}

#[test]
fn unit_guard_miss_silent() {
    // Probe W1: a change that is NOT "entries" leaves everything alone —
    // no toggle, no reset, no tooltip update.
    let log = RefCell::new(Vec::new());
    let mut state = ZapBarState { hovered_index: 5 };
    will_update(
        &mut state,
        |_| false,
        0,
        |n, f| log.borrow_mut().push(format!("toggle|{n}|{f}")),
        || log.borrow_mut().push("updateTooltips".to_string()),
    );
    assert!(log.borrow().is_empty());
    assert_eq!(state.hovered_index, 5);
}

#[test]
fn unit_entries_property_name_rides_seam() {
    // The «entries» literal is the changed-properties name the port reads
    // (port-owned VERBATIM; the seam witnesses it).
    let seen = RefCell::new(Vec::new());
    let mut state = ZapBarState { hovered_index: -1 };
    will_update(
        &mut state,
        |p| {
            seen.borrow_mut().push(p.to_string());
            false
        },
        0,
        |_, _| {},
        || {},
    );
    assert_eq!(*seen.borrow(), vec!["entries".to_string()]);
}

#[test]
fn unit_empty_entries_toggles_true() {
    // Probe W2: entries length 0 → toggleAttribute("empty", true) — the
    // `!entries.length` negation is port-side.
    let log = RefCell::new(Vec::new());
    let mut state = ZapBarState { hovered_index: 5 };
    will_update(
        &mut state,
        |_| true,
        0,
        |n, f| log.borrow_mut().push(format!("toggle|{n}|{f}")),
        || log.borrow_mut().push("updateTooltips".to_string()),
    );
    assert_eq!(log.borrow()[0], "toggle|empty|true");
    assert_eq!(state.hovered_index, -1);
}

#[test]
fn unit_nonempty_entries_toggles_false() {
    // Probe W3: entries length > 0 → toggleAttribute("empty", false).
    let log = RefCell::new(Vec::new());
    let mut state = ZapBarState { hovered_index: -1 };
    will_update(
        &mut state,
        |_| true,
        3,
        |n, f| log.borrow_mut().push(format!("toggle|{n}|{f}")),
        || log.borrow_mut().push("updateTooltips".to_string()),
    );
    assert_eq!(log.borrow()[0], "toggle|empty|false");
}

#[test]
fn unit_leg_order() {
    // Probe W4: toggle FIRST, then the reset, then the tooltip update.
    let log = RefCell::new(Vec::new());
    let mut state = ZapBarState { hovered_index: 2 };
    will_update(
        &mut state,
        |_| true,
        0,
        |n, f| log.borrow_mut().push(format!("toggle|{n}|{f}")),
        || log.borrow_mut().push("updateTooltips".to_string()),
    );
    assert!(log.borrow()[0].starts_with("toggle|"));
    assert_eq!(log.borrow()[1], "updateTooltips");
    assert_eq!(state.hovered_index, -1);
}

#[test]
fn unit_hovered_reset_from_any_value() {
    // The reset writes -1 regardless of the prior hovered index (the
    // shared ZapBarState carrier — on_hover/on_unhover write it too).
    for prior in [0i64, 1, 42, i64::MAX] {
        let mut state = ZapBarState {
            hovered_index: prior,
        };
        will_update(&mut state, |_| true, 1, |_, _| {}, || {});
        assert_eq!(state.hovered_index, -1, "prior={prior}");
    }
}

#[test]
fn unit_update_tooltips_fires_once() {
    // The #updateTooltips delegation (Q0613) fires exactly once per
    // guarded call (the seam is invoked, not re-modelled).
    let count = RefCell::new(0usize);
    let mut state = ZapBarState { hovered_index: -1 };
    will_update(
        &mut state,
        |_| true,
        1,
        |_, _| {},
        || *count.borrow_mut() += 1,
    );
    assert_eq!(*count.borrow(), 1);
}

#[test]
fn unit_reference_matrix() {
    // The port legs equal the independent reference over the
    // guard × entries-length matrix.
    for has_entries in [false, true] {
        for entries_len in [0usize, 1, 7] {
            for prior in [0i64, 5] {
                let log = RefCell::new(Vec::new());
                let mut state = ZapBarState {
                    hovered_index: prior,
                };
                will_update(
                    &mut state,
                    |_| has_entries,
                    entries_len,
                    |n, f| log.borrow_mut().push(format!("toggle|{n}|{f}")),
                    || log.borrow_mut().push("updateTooltips".to_string()),
                );
                let reference = RefCell::new(Vec::new());
                let ref_hovered =
                    reference_will_update(has_entries, entries_len, prior, &reference);
                assert_eq!(
                    *log.borrow(),
                    *reference.borrow(),
                    "has={has_entries} len={entries_len} prior={prior}"
                );
                assert_eq!(state.hovered_index, ref_hovered);
            }
        }
    }
}
