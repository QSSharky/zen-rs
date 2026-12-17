// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `checkPinsExistence()` —
// `src/zen/spaces/ZenSpace.mjs:719` (Q2562): the pins-existence
// watcher (STRICT `>` — equality lands in the ELSE leg; the
// else leg removes the attribute FIRST and then fires the
// Q2520 collapsed=false delegate — DEFERRED setter, host seam).
// Pins from probe b129_probe.js P3/P4/P5/P6 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::{check_pins_existence, has_pinned_tabs};

/// Run the port; returns the effect record.
fn run(children: usize, initial: usize, rec: &std::cell::RefCell<Vec<String>>) {
    check_pins_existence(
        || children,
        initial,
        |name, value| rec.borrow_mut().push(format!("set:{name}={value}")),
        |name| rec.borrow_mut().push(format!("remove:{name}")),
        || rec.borrow_mut().push("collapsed-false".to_string()),
    );
}

#[test]
fn unit_greater_sets_attribute() {
    // P3a: children > initial → the SET leg with the VERBATIM
    // "haspinnedtabs"/"true" pair.
    let rec = std::cell::RefCell::new(Vec::new());
    run(5, 3, &rec);
    assert_eq!(*rec.borrow(), vec!["set:haspinnedtabs=true"]);
}

#[test]
fn unit_equality_lands_in_else_leg() {
    // P3b QUIRK: STRICT `>` — EQUALITY (3 == 3) lands in the
    // ELSE leg (remove + delegate).
    let rec = std::cell::RefCell::new(Vec::new());
    run(3, 3, &rec);
    assert_eq!(
        *rec.borrow(),
        vec!["remove:haspinnedtabs", "collapsed-false"]
    );
}

#[test]
fn unit_less_removes_and_delegates() {
    // P3c: children < initial → the full else leg.
    let rec = std::cell::RefCell::new(Vec::new());
    run(1, 3, &rec);
    assert_eq!(
        *rec.borrow(),
        vec!["remove:haspinnedtabs", "collapsed-false"]
    );
}

#[test]
fn unit_else_order_pinned() {
    // P3d: the else leg order — removeAttribute FIRST, the
    // collapsed=false delegate SECOND.
    let rec = std::cell::RefCell::new(Vec::new());
    run(0, 1, &rec);
    let rec = rec.borrow();
    assert_eq!(rec[0], "remove:haspinnedtabs");
    assert_eq!(rec[1], "collapsed-false");
}

#[test]
fn unit_exactly_one_effect_per_leg() {
    // The SET leg: exactly ONE write, no remove, no delegate.
    let counts = std::cell::Cell::new((0_usize, 0_usize, 0_usize));
    check_pins_existence(
        || 9,
        3,
        |_, _| counts.set((counts.get().0 + 1, counts.get().1, counts.get().2)),
        |_| counts.set((counts.get().0, counts.get().1 + 1, counts.get().2)),
        || counts.set((counts.get().0, counts.get().1, counts.get().2 + 1)),
    );
    assert_eq!(counts.get(), (1, 0, 0));
    // The else leg: exactly one remove + one delegate.
    check_pins_existence(
        || 0,
        3,
        |_, _| counts.set((counts.get().0 + 1, counts.get().1, counts.get().2)),
        |_| counts.set((counts.get().0, counts.get().1 + 1, counts.get().2)),
        || counts.set((counts.get().0, counts.get().1, counts.get().2 + 1)),
    );
    assert_eq!(counts.get(), (1, 1, 1));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference (ZenSpace.mjs:720-728): the strict
    // greater-than branch.
    let reference = |children: usize, initial: usize| -> Vec<String> {
        if children > initial {
            vec!["set:haspinnedtabs=true".to_string()]
        } else {
            vec![
                "remove:haspinnedtabs".to_string(),
                "collapsed-false".to_string(),
            ]
        }
    };
    for children in [0_usize, 1, 3, 5, 100] {
        for initial in [0_usize, 3, 100] {
            let rec = std::cell::RefCell::new(Vec::new());
            run(children, initial, &rec);
            assert_eq!(
                *rec.borrow(),
                reference(children, initial),
                "children={children} initial={initial}"
            );
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P5: 1000 calls — the identical record per pair.
    for i in 0..1000 {
        let children = i % 4;
        let initial = 2;
        let rec = std::cell::RefCell::new(Vec::new());
        run(children, initial, &rec);
        assert_eq!(*rec.borrow(), reference_local(children > initial), "i={i}");
    }
}

fn reference_local(greater: bool) -> Vec<String> {
    if greater {
        vec!["set:haspinnedtabs=true".to_string()]
    } else {
        vec![
            "remove:haspinnedtabs".to_string(),
            "collapsed-false".to_string(),
        ]
    }
}

#[test]
fn security_literals_fixed() {
    // P6a/P6b: the attribute name and value are FIXED literals
    // in the port; the counts are host data (usize) — no
    // interpretation surface.
    let rec = std::cell::RefCell::new(Vec::new());
    run(usize::MAX, 0, &rec);
    assert_eq!(*rec.borrow(), vec!["set:haspinnedtabs=true"]);
    assert!(!rec.borrow()[0].contains('<'));
}

#[test]
fn family_link_b121_read_write_pair() {
    // P4c: "haspinnedtabs" is the B121 has_pinned_tabs getter
    // spelling — the getter READS, this port WRITES/REMOVES the
    // same attribute. The Q2520 delegate (P4d) is the deferred
    // collapsed setter (host seam).
    let mut seen = String::new();
    has_pinned_tabs(|name| {
        seen = name.to_string();
        false
    });
    assert_eq!(seen, "haspinnedtabs");
    let rec = std::cell::RefCell::new(Vec::new());
    run(5, 3, &rec);
    assert_eq!(*rec.borrow(), vec!["set:haspinnedtabs=true"]);
}
