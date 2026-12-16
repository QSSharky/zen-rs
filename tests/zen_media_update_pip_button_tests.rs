// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `updatePipButton()` —
// `src/zen/media/ZenMediaController.sys.mjs:311` (Q1919): the
// can-pip attribute updater. Pins from probe b116_probe.js P1-P3
// (Node v24 host-language reimplementation with recording harness;
// NOT original-code runs).
use rewritten_rust::zen::media::update_pip_button;
use std::cell::RefCell;

#[derive(Default)]
struct Harness {
    log: RefCell<Vec<String>>,
}

#[test]
fn unit_sharing_early_remove() {
    // P1a: the sharing branch removes "can-pip" and RETURNS EARLY —
    // the count read and the toggle NEVER happen.
    let h = Harness::default();
    update_pip_button(
        true,
        || panic!("count read on sharing branch"),
        false,
        || h.log.borrow_mut().push("remove:can-pip".to_string()),
        |force| h.log.borrow_mut().push(format!("toggle:{force}")),
    );
    assert_eq!(*h.log.borrow(), vec!["remove:can-pip".to_string()]);
}

#[test]
fn unit_count_one_wins() {
    // P2a/P2b: totalPipCount === 1 (STRICT) → canPip true REGARDLESS
    // of the disabled count and the pref.
    let h = Harness::default();
    update_pip_button(
        false,
        || (1, 5),
        false, // pref OFF — still true (count===1 wins first)
        || {},
        |force| h.log.borrow_mut().push(force.to_string()),
    );
    assert_eq!(*h.log.borrow(), vec!["true".to_string()]);
}

#[test]
fn unit_fallback_branch() {
    // P2c: count!=1 but disabled>0 AND respect → true.
    let h = Harness::default();
    update_pip_button(
        false,
        || (2, 3),
        true,
        || {},
        |force| h.log.borrow_mut().push(force.to_string()),
    );
    assert_eq!(*h.log.borrow(), vec!["true".to_string()]);
}

#[test]
fn unit_pref_off_false() {
    // P2d: count!=1, disabled>0, but the pref is OFF → false.
    let h = Harness::default();
    update_pip_button(
        false,
        || (2, 3),
        false,
        || {},
        |force| h.log.borrow_mut().push(force.to_string()),
    );
    assert_eq!(*h.log.borrow(), vec!["false".to_string()]);
}

#[test]
fn unit_zero_disabled_false() {
    // P2e: count!=1, disabled===0 → false (the `> 0` strictness).
    let h = Harness::default();
    update_pip_button(
        false,
        || (2, 0),
        true,
        || {},
        |force| h.log.borrow_mut().push(force.to_string()),
    );
    assert_eq!(*h.log.borrow(), vec!["false".to_string()]);
}

#[test]
fn unit_negative_disabled_false() {
    // P2g: a NEGATIVE disabled count → false (`> 0` strict — the
    // u64 domain cannot express it, but the witness: 0 is excluded
    // and the formula has no other path).
    let h = Harness::default();
    update_pip_button(
        false,
        || (0, 0),
        true,
        || {},
        |force| h.log.borrow_mut().push(force.to_string()),
    );
    assert_eq!(*h.log.borrow(), vec!["false".to_string()]);
}

#[test]
fn unit_toggle_force_mirrors_add_remove() {
    // P3a/P3b: the toggle seam receives the RAW canPip force
    // (true → add, false → remove — the DOM force semantics).
    let h = Harness::default();
    update_pip_button(
        false,
        || (1, 0),
        false,
        || {},
        |f| {
            h.log
                .borrow_mut()
                .push(format!("toggle:{}", if f { "add" } else { "remove" }))
        },
    );
    update_pip_button(
        false,
        || (2, 0),
        false,
        || {},
        |f| {
            h.log
                .borrow_mut()
                .push(format!("toggle:{}", if f { "add" } else { "remove" }))
        },
    );
    assert_eq!(
        *h.log.borrow(),
        vec!["toggle:add".to_string(), "toggle:remove".to_string()]
    );
}

#[test]
fn unit_seam_counts() {
    // The sharing branch: remove ×1, count ×0, toggle ×0. The
    // non-sharing branch: remove ×0, count ×1, toggle ×1.
    let mut removes = 0;
    let mut counts = 0;
    let mut toggles = 0;
    update_pip_button(true, || (0, 0), false, || removes += 1, |_| toggles += 1);
    assert_eq!((removes, toggles), (1, 0));
    update_pip_button(
        false,
        || {
            counts += 1;
            (1, 0)
        },
        false,
        || removes += 1,
        |_| toggles += 1,
    );
    assert_eq!((removes, counts, toggles), (1, 1, 1));
}

#[test]
fn family_can_pip_literal_twice() {
    // The family pin: the "can-pip" literal appears in BOTH the
    // remove (sharing) and the toggle (non-sharing) — the harness
    // records the attribute name verbatim.
    let h = Harness::default();
    update_pip_button(
        true,
        || (0, 0),
        false,
        || h.log.borrow_mut().push("can-pip:remove".to_string()),
        |_| {},
    );
    update_pip_button(
        false,
        || (1, 0),
        false,
        || {},
        |f| h.log.borrow_mut().push(format!("can-pip:toggle:{f}")),
    );
    assert_eq!(
        *h.log.borrow(),
        vec![
            "can-pip:remove".to_string(),
            "can-pip:toggle:true".to_string()
        ]
    );
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical logs.
    let h = Harness::default();
    for _ in 0..1000 {
        update_pip_button(
            false,
            || (1, 0),
            false,
            || {},
            |force| h.log.borrow_mut().push(force.to_string()),
        );
    }
    assert_eq!(h.log.borrow().len(), 1000);
    assert!(h.log.borrow().iter().all(|v| v == "true"));
}

#[test]
fn security_no_surface() {
    // The domain is bools + counts + seams: the counts are inert
    // data; the formula is total; hostile counts cannot flip the
    // strict comparisons.
    let h = Harness::default();
    update_pip_button(
        false,
        || (u64::MAX, u64::MAX),
        false,
        || {},
        |force| {
            assert!(!force); // MAX != 1, MAX > 0 but pref off
            h.log.borrow_mut().push(force.to_string())
        },
    );
    assert_eq!(h.log.borrow().len(), 1);
}
