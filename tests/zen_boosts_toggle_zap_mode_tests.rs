// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::boosts::toggle_zap_mode;

// The observed log: every seam effect rides as a tagged string, in
// call order (the order-witness carrier — the family convention).
type Log = Rc<RefCell<Vec<String>>>;

fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

fn push(log: &Log, entry: &str) {
    log.borrow_mut().push(entry.to_string());
}

fn overlay_tag(mode: Option<&str>) -> String {
    match mode {
        Some(m) => format!("overlay:{}", m),
        None => "overlay:undefined".to_string(),
    }
}

#[test]
fn unit_zap_state_same_mode_disables_only() {
    // Observed contract (:216-221): the ZAP state + sameMode leg —
    // the disable (:218) fires, the sameMode compare (:217) happens
    // BEFORE it, and the early return (:220) skips everything else
    // (probe T1 pin).
    let log = new_log();
    let (l1, l2, l3, l4, l5) = (
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
    );
    toggle_zap_mode(
        Some("zap"),
        "zap",
        "zap",
        || push(&l1, "disable"),
        || {
            push(&l2, "matching");
            Vec::new()
        },
        |m| push(&l3, &format!("clear:{}", m.join(","))),
        |t| push(&l4, &format!("notify:{}", t)),
        |o| push(&l5, &overlay_tag(o)),
    );
    assert_eq!(log.borrow().join("|"), "disable");
}

#[test]
fn unit_zap_state_diff_mode_disables_then_overlay() {
    // Observed contract (:216-221 + :235): the ZAP state, the mode
    // DIFFERS from #zapMode (:217) — the disable fires, the sameMode
    // early return does NOT trigger, the non-focus mode skips the
    // focus branch and starts the overlay with the mode AS-IS (probe
    // T2 pin — the Q0675 default is NOT applied here).
    let log = new_log();
    let (l1, l2, l3, l4, l5) = (
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
    );
    toggle_zap_mode(
        Some("zap"),
        "zap",
        "focus",
        || push(&l1, "disable"),
        || {
            push(&l2, "matching");
            Vec::new()
        },
        |m| push(&l3, &format!("clear:{}", m.join(","))),
        |t| push(&l4, &format!("notify:{}", t)),
        |o| push(&l5, &overlay_tag(o)),
    );
    assert_eq!(log.borrow().join("|"), "disable|overlay:zap");
}

#[test]
fn unit_zap_state_focus_matching_clears_notifies_twice() {
    // Observed contract (:226-233): the ZAP state + the focus mode +
    // a NON-EMPTY matching list — the disable fires first (:218),
    // then the clear (:229, the "focus" literal is port-side), then
    // the TWO notifies (:230-231, the verbatim topics in order), and
    // the early return (:232) SKIPS the overlay (probe T3 pin).
    let log = new_log();
    let matching: Rc<RefCell<Vec<String>>> =
        Rc::new(RefCell::new(vec!["s1".to_string(), "s2".to_string()]));
    let (l1, l2, l3, l4, l5) = (
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
    );
    let m1 = Rc::clone(&matching);
    toggle_zap_mode(
        Some("focus"),
        "zap",
        "zap",
        || push(&l1, "disable"),
        move || {
            push(&l2, "matching");
            m1.borrow().clone()
        },
        move |m| push(&l3, &format!("clear:{}", m.join(","))),
        move |t| push(&l4, &format!("notify:{}", t)),
        move |o| push(&l5, &overlay_tag(o)),
    );
    assert_eq!(
        log.borrow().join("|"),
        "disable|matching|clear:s1,s2|notify:zap-list-update|notify:zap-state-update"
    );
}

#[test]
fn unit_zap_state_focus_empty_matching_overlays() {
    // Observed contract (:226-234 + :235): the focus mode with an
    // EMPTY matching list — the length truthiness (:228) fails, the
    // clear/notify legs NEVER run, the overlay starts with the
    // focus mode (probe T4 pin).
    let log = new_log();
    let (l1, l2, l3, l4, l5) = (
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
    );
    toggle_zap_mode(
        Some("focus"),
        "zap",
        "zap",
        || push(&l1, "disable"),
        || {
            push(&l2, "matching");
            Vec::new()
        },
        |m| push(&l3, &format!("clear:{}", m.join(","))),
        |t| push(&l4, &format!("notify:{}", t)),
        |o| push(&l5, &overlay_tag(o)),
    );
    assert_eq!(log.borrow().join("|"), "disable|matching|overlay:focus");
}

#[test]
fn unit_none_state_overlays_without_disable() {
    // Observed contract (:216/:222): the NONE state — the first
    // branch skips (state != ZAP), the else-if does NOT return
    // (state == NONE), the disable NEVER fires, the overlay starts
    // (probe T5 pin).
    let log = new_log();
    let (l1, l2, l3, l4, l5) = (
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
    );
    toggle_zap_mode(
        Some("zap"),
        "none",
        "zap",
        || push(&l1, "disable"),
        || {
            push(&l2, "matching");
            Vec::new()
        },
        |m| push(&l3, &format!("clear:{}", m.join(","))),
        |t| push(&l4, &format!("notify:{}", t)),
        |o| push(&l5, &overlay_tag(o)),
    );
    assert_eq!(log.borrow().join("|"), "overlay:zap");
}

#[test]
fn unit_picker_state_zero_legs() {
    // Observed contract (:222-224): the PICKER state (anything that
    // is neither ZAP nor NONE) — the else-if RETURNS, ZERO legs run
    // (probe T6 pin).
    let log = new_log();
    let (l1, l2, l3, l4, l5) = (
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
    );
    toggle_zap_mode(
        Some("zap"),
        "picker",
        "zap",
        || push(&l1, "disable"),
        || {
            push(&l2, "matching");
            Vec::new()
        },
        |m| push(&l3, &format!("clear:{}", m.join(","))),
        |t| push(&l4, &format!("notify:{}", t)),
        |o| push(&l5, &overlay_tag(o)),
    );
    assert_eq!(log.borrow().join("|"), "");
}

#[test]
fn unit_none_state_focus_matching_clears_without_disable() {
    // Observed contract (:222 NONE passthrough + :226-232): the
    // NONE state + the focus mode + a NON-EMPTY matching list — the
    // clear/notify legs run WITHOUT the disable (the ZAP-only leg)
    // and the overlay is SKIPPED (probe T7 pin).
    let log = new_log();
    let matching: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(vec!["s".to_string()]));
    let (l1, l2, l3, l4, l5) = (
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
    );
    let m1 = Rc::clone(&matching);
    toggle_zap_mode(
        Some("focus"),
        "none",
        "zap",
        || push(&l1, "disable"),
        move || {
            push(&l2, "matching");
            m1.borrow().clone()
        },
        move |m| push(&l3, &format!("clear:{}", m.join(","))),
        move |t| push(&l4, &format!("notify:{}", t)),
        move |o| push(&l5, &overlay_tag(o)),
    );
    assert_eq!(
        log.borrow().join("|"),
        "matching|clear:s|notify:zap-list-update|notify:zap-state-update"
    );
}

#[test]
fn unit_same_mode_wins_over_focus_branch() {
    // Observed contract (:217-221): the ZAP state + the mode EQUALS
    // #zapMode ("focus") — the sameMode early return (:220) wins
    // OVER the focus branch: the matching seam NEVER runs even
    // though the mode is "focus" (probe T8 pin — the branch
    // exclusivity).
    let log = new_log();
    let (l1, l2, l3, l4, l5) = (
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
    );
    toggle_zap_mode(
        Some("focus"),
        "zap",
        "focus",
        || push(&l1, "disable"),
        || {
            push(&l2, "matching");
            Vec::new()
        },
        |m| push(&l3, &format!("clear:{}", m.join(","))),
        |t| push(&l4, &format!("notify:{}", t)),
        |o| push(&l5, &overlay_tag(o)),
    );
    assert_eq!(log.borrow().join("|"), "disable");
}

#[test]
fn unit_none_mode_rides_as_is_to_overlay() {
    // Observed contract (:235): the None mode (the observed caller
    // :145 pins it via the ternary — UNREACHABLE, QUIRK) rides
    // AS-IS: the focus compare fails, the overlay seam receives
    // None (the Q0675 `mode = "zap"` default lives THERE, not here)
    // (probe T9 pin).
    let log = new_log();
    let (l1, l2, l3, l4, l5) = (
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
    );
    toggle_zap_mode(
        None,
        "none",
        "zap",
        || push(&l1, "disable"),
        || {
            push(&l2, "matching");
            Vec::new()
        },
        |m| push(&l3, &format!("clear:{}", m.join(","))),
        |t| push(&l4, &format!("notify:{}", t)),
        |o| push(&l5, &overlay_tag(o)),
    );
    assert_eq!(log.borrow().join("|"), "overlay:undefined");
}

#[test]
fn unit_notify_topics_verbatim_and_ordered() {
    // VERBATIM pin (:230-231): the topics are EXACTLY
    // "zap-list-update" then "zap-state-update" — the fixed
    // literals, in the fixed order, BOTH or NEITHER (the clear-path
    // all-or-nothing — the family convention).
    let log = new_log();
    let matching: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(vec!["s".to_string()]));
    let (l1, l2, l3, l4, l5) = (
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
    );
    let m1 = Rc::clone(&matching);
    toggle_zap_mode(
        Some("focus"),
        "none",
        "zap",
        || push(&l1, "disable"),
        move || {
            push(&l2, "matching");
            m1.borrow().clone()
        },
        move |m| push(&l3, &format!("clear:{}", m.join(","))),
        move |t| push(&l4, &format!("notify:{}", t)),
        move |o| push(&l5, &overlay_tag(o)),
    );
    let entries = log.borrow();
    let topics: Vec<&str> = entries
        .iter()
        .filter_map(|e| e.strip_prefix("notify:"))
        .collect();
    assert_eq!(topics, vec!["zap-list-update", "zap-state-update"]);
    // The negative leg: the EMPTY matching list => ZERO notifies.
    let log2 = new_log();
    let (n4, n5) = (Rc::clone(&log2), Rc::clone(&log2));
    toggle_zap_mode(
        Some("focus"),
        "none",
        "zap",
        || {},
        || Vec::new(),
        |_| {},
        |t| push(&n4, &format!("notify:{}", t)),
        |o| push(&n5, &overlay_tag(o)),
    );
    assert_eq!(log2.borrow().join("|"), "overlay:focus");
}

#[test]
fn unit_clear_receives_matching_verbatim_in_order() {
    // VERBATIM pin (:229): the clear seam receives the matching
    // list EXACTLY as the matching seam produced it — same elements,
    // same order (the list rides through untouched).
    let log = new_log();
    let matching: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(vec![
        "z".to_string(),
        "a".to_string(),
        "m".to_string(),
    ]));
    let (l1, l2, l3, l4, l5) = (
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
    );
    let m1 = Rc::clone(&matching);
    toggle_zap_mode(
        Some("focus"),
        "none",
        "zap",
        || push(&l1, "disable"),
        move || {
            push(&l2, "matching");
            m1.borrow().clone()
        },
        move |m| push(&l3, &format!("clear:{}", m.join(","))),
        move |t| push(&l4, &format!("notify:{}", t)),
        move |o| push(&l5, &overlay_tag(o)),
    );
    assert!(log.borrow().contains(&"clear:z,a,m".to_string()));
}

#[test]
fn unit_robustness_all_state_mode_combos_no_panic() {
    // Security/robustness pin: the state and mode strings are
    // UNTRUSTED (the caller :145 ternary + arbitrary states) — every
    // combination runs WITHOUT panicking; the ZAP/NONE legs stay
    // deterministic (the strict === compares — «ZAP»/«» are NOT
    // ZAP/NONE).
    let states = ["zap", "none", "picker", "", "ZAP", "other"];
    let modes: [Option<&str>; 5] = [Some("zap"), Some("focus"), Some(""), None, Some("other")];
    for state in states {
        for mode in modes {
            let log = new_log();
            let (l1, l2, l3, l4, l5) = (
                Rc::clone(&log),
                Rc::clone(&log),
                Rc::clone(&log),
                Rc::clone(&log),
                Rc::clone(&log),
            );
            toggle_zap_mode(
                mode,
                state,
                "zap",
                || push(&l1, "disable"),
                || {
                    push(&l2, "matching");
                    Vec::new()
                },
                |m| push(&l3, &format!("clear:{}", m.join(","))),
                |t| push(&l4, &format!("notify:{}", t)),
                |o| push(&l5, &overlay_tag(o)),
            );
            // The picker-ish states (not zap/none) => ZERO legs;
            // everything else => at least the overlay leg.
            if state != "zap" && state != "none" {
                assert_eq!(log.borrow().join("|"), "");
            } else {
                assert!(!log.borrow().is_empty());
            }
        }
    }
}
