// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `_collapseTrackedElement()` —
// `src/zen/compact-mode/ZenCompactMode.mjs:984` (Q0996 — size 9): the
// missing-target guard + the expand-attribute write + the flash-timeout
// clear keyed "has-hover" + id. Citation: ZenCompactMode.mjs:984 — the
// queue row Q0996 (own line, exact, no range). Pins from probe
// b339_probe.js CT1-CT5 (Node host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::compact_mode::{clear_all_hover_states, collapse_tracked_element};
use std::cell::RefCell;

fn run_collapse(tracked: Option<(u64, String)>, log: &RefCell<Vec<String>>) {
    collapse_tracked_element(
        tracked,
        |handle, value| {
            log.borrow_mut().push(format!("e:{}:{}", handle, value));
        },
        |id| {
            log.borrow_mut().push(format!("f:{}", id));
        },
    );
}

/// The IN-TEST reference — the guard-then-two-legs sequence model.
fn ref_collapse(tracked: Option<(u64, String)>) -> Vec<String> {
    match tracked {
        None => vec![],
        Some((handle, id)) => vec![format!("e:{}:false", handle), format!("f:has-hover{}", id)],
    }
}

#[test]
fn unit_main_behavior() {
    // CT2: the tracked element present — expand(false) FIRST, then the
    // flash clear keyed "has-hover" + id (plain concatenation).
    let log = RefCell::new(Vec::<String>::new());
    run_collapse(Some((7, "urlbar".to_string())), &log);
    assert_eq!(*log.borrow(), vec!["e:7:false", "f:has-hoverurlbar"]);
}

#[test]
fn unit_guard_no_tracked() {
    // CT1: the missing tracked element (the JS `!target`) — the early
    // return touches NO seam.
    let log = RefCell::new(Vec::<String>::new());
    run_collapse(None, &log);
    assert!(log.borrow().is_empty());
}

#[test]
fn behavioral_domain_reference() {
    // The reference model vs the port across the domain.
    let cases = [
        None,
        Some((7, "urlbar".to_string())),
        Some((7, String::new())),
        Some((3, "a b".to_string())),
        Some((0, "zero-handle".to_string())),
    ];
    for case in cases {
        let expected = ref_collapse(case.clone());
        let debug = format!("{:?}", case);
        let log = RefCell::new(Vec::<String>::new());
        run_collapse(case, &log);
        assert_eq!(*log.borrow(), expected, "case {}", debug);
    }
}

#[test]
fn edge_empty_id() {
    // CT3: an empty id — the key is the BARE prefix.
    let log = RefCell::new(Vec::<String>::new());
    run_collapse(Some((7, String::new())), &log);
    assert_eq!(*log.borrow(), vec!["e:7:false", "f:has-hover"]);
}

#[test]
fn edge_special_id() {
    // CT4: special characters in the id — concatenation WITHOUT any
    // separator (the JS `+` string semantics).
    let log = RefCell::new(Vec::<String>::new());
    run_collapse(Some((3, "a b".to_string())), &log);
    assert_eq!(*log.borrow(), vec!["e:3:false", "f:has-hovera b"]);
}

#[test]
fn family_contrast_with_clear_all() {
    // The family contrast: `clear_all_hover_states` (Q0998, same
    // module) shares the expand/flash seam pair BUT leads with the
    // stop-tracking leg and walks a LIST — the single-target collapse
    // has neither leg. The same target through both members:
    // collapse -> 2 entries; clear (one passing entry) -> 3 entries
    // (stop FIRST, then the same expand+flash pair).
    let collapse_log = RefCell::new(Vec::<String>::new());
    run_collapse(Some((7, "urlbar".to_string())), &collapse_log);
    assert_eq!(
        *collapse_log.borrow(),
        vec!["e:7:false", "f:has-hoverurlbar"]
    );

    let clear_log = RefCell::new(Vec::<String>::new());
    clear_all_hover_states(
        || clear_log.borrow_mut().push("stop".to_string()),
        &[(7, "urlbar".to_string())],
        |_, _| false,
        |_, _| true,
        |handle, value| {
            clear_log
                .borrow_mut()
                .push(format!("e:{}:{}", handle, value));
        },
        |id| clear_log.borrow_mut().push(format!("f:{}", id)),
    );
    assert_eq!(
        *clear_log.borrow(),
        vec!["stop", "e:7:false", "f:has-hoverurlbar"]
    );
}

#[test]
fn purity_1000_calls() {
    // CT5: x1000 — the identical two-entry log every call (the port is
    // a pure plan; the singleton state rides the host seams).
    let log = RefCell::new(Vec::<String>::new());
    for _ in 0..1000 {
        run_collapse(Some((7, "urlbar".to_string())), &log);
    }
    let entries = log.borrow();
    assert_eq!(entries.len(), 2000);
    assert_eq!(entries[1998], "e:7:false");
    assert_eq!(entries[1999], "f:has-hoverurlbar");
}
