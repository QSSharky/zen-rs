// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B241 (2026-12-27): backs queue Q1818 updateOpenLabel --
// original src/zen/little-window/ZenLittleWindowChrome.mjs:751 (the
// private method `#updateOpenLabel()`). Ground truth: probe
// b241_probe.js 17/17 (this file backs pins P1.1-P1.7). Complexity
// 16 <= 20 -- the floor-7 test set (the GOAL section 3 rule); the
// pins fold 1:1 (present-branch title + space l10n, absent-branch
// fallback l10n, the ?? fold, the nullish-name port-default
// divergence, the exact literals, exactly-once + purity, the guard
// matrix). State: Rc<RefCell> leg logs (bind-first for EVERY closure
// capture -- the E0597 lesson, b235-b240).
#![forbid(unsafe_code)]
use rewritten_rust::zen::little_window::update_open_label;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn state() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

/// Runs the port with logging seams; answers (title, l10n call).
fn run_port(
    active_present: bool,
    active_name: Option<&str>,
    log: &Log,
) -> (String, Option<(&'static str, Option<String>)>) {
    let title_out: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let l10n_out: Rc<RefCell<Option<(&'static str, Option<String>)>>> = Rc::new(RefCell::new(None));
    let owned_name = active_name.map(str::to_string);
    update_open_label(
        active_present,
        owned_name,
        {
            // Bind-first for EVERY closure capture (the E0597 lesson,
            // b235-b240): each closure gets its OWN clone.
            let log_c = Rc::clone(log);
            let title_c = Rc::clone(&title_out);
            move |title| {
                log_c.borrow_mut().push("title".to_string());
                *title_c.borrow_mut() = Some(title);
            }
        },
        {
            let log_c = Rc::clone(log);
            move |name| {
                log_c.borrow_mut().push(format!("shorten:{name}"));
                format!("S({name})")
            }
        },
        {
            let log_c = Rc::clone(log);
            let l10n_c = Rc::clone(&l10n_out);
            move |id, space| {
                log_c.borrow_mut().push("l10n".to_string());
                *l10n_c.borrow_mut() = Some((id, space));
            }
        },
    );
    // Bind-first for the tail expression: a borrow created in the tail
    // would outlive the Rc locals (the E0597 tail-expression variant).
    let title = title_out.borrow().clone().unwrap_or_default();
    let l10n = l10n_out.borrow().clone();
    (title, l10n)
}

// P1.1 + P1.4: active present with a name -- the title takes the name,
// the space-branch l10n fires with the shorten pass-through, and the
// title write runs BEFORE the l10n seam.
#[test]
fn t1_active_present_name() {
    let log = state();
    let (title, l10n) = run_port(true, Some("Work"), &log);
    assert_eq!(title, "Work");
    assert_eq!(
        l10n,
        Some((
            "zen-little-window-open-in-space",
            Some("S(Work)".to_string())
        ))
    );
    let entries = log.borrow();
    assert_eq!(entries.first().map(String::as_str), Some("title"));
    assert_eq!(entries.last().map(String::as_str), Some("l10n"));
    assert!(entries.contains(&"shorten:Work".to_string()));
}

// P1.3: active absent -- the title answers "" and the fallback l10n
// fires with NO space argument (the two-argument JS call).
#[test]
fn t2_active_absent() {
    let log = state();
    let (title, l10n) = run_port(false, None, &log);
    assert_eq!(title, "");
    assert_eq!(l10n, Some(("zen-little-window-open-in-new-window", None)));
    let entries = log.borrow();
    assert!(!entries.iter().any(|e| e.starts_with("shorten:")));
}

// P1.5 port-side: the nullish name -- the JS passes undefined to
// shortenSpaceName (the probe pins "S(undefined)"); the port defaults
// the seam input to "" (the recorded divergence -- the JSDoc contract
// excludes the case); the gate is STILL taken (presence).
#[test]
fn t3_nullish_name_port_default() {
    let log = state();
    let (title, l10n) = run_port(true, None, &log);
    assert_eq!(title, "");
    assert_eq!(
        l10n,
        Some(("zen-little-window-open-in-space", Some("S()".to_string())))
    );
    assert!(log.borrow().contains(&"shorten:".to_string()));
}

// P1.2: the empty name -- the title stays "" and the shorten leg
// receives the empty string (the ?? does NOT fire -- "" is not
// nullish; the && truthiness domain is the fill-port's concern).
#[test]
fn t4_empty_name() {
    let log = state();
    let (title, l10n) = run_port(true, Some(""), &log);
    assert_eq!(title, "");
    assert_eq!(
        l10n,
        Some(("zen-little-window-open-in-space", Some("S()".to_string())))
    );
}

// P1.6: both l10n literals exact (the VERBATIM port-owned ids).
#[test]
fn t5_literals_exact() {
    let log_taken = state();
    let (_, l10n_taken) = run_port(true, Some("A"), &log_taken);
    let log_fallback = state();
    let (_, l10n_fallback) = run_port(false, None, &log_fallback);
    assert_eq!(l10n_taken.unwrap().0, "zen-little-window-open-in-space");
    assert_eq!(
        l10n_fallback.unwrap().0,
        "zen-little-window-open-in-new-window"
    );
}

// Exactly-once + purity: the taken branch fires title x1 + shorten x1
// + l10n x1 (THREE log entries, no others); the fallback branch fires
// title x1 + l10n x1 with ZERO shorten legs.
#[test]
fn t6_exactly_once_purity() {
    let log_taken = state();
    let _ = run_port(true, Some("A"), &log_taken);
    let taken = log_taken.borrow();
    assert_eq!(taken.len(), 3);
    assert_eq!(
        taken.iter().filter(|e| *e == "title").count(),
        1,
        "title exactly once"
    );
    assert_eq!(
        taken.iter().filter(|e| e.starts_with("shorten:")).count(),
        1,
        "shorten exactly once (taken branch)"
    );
    assert_eq!(
        taken.iter().filter(|e| *e == "l10n").count(),
        1,
        "l10n exactly once"
    );
    drop(taken);
    let log_fallback = state();
    let _ = run_port(false, None, &log_fallback);
    let entries = log_fallback.borrow();
    assert_eq!(entries.len(), 2);
    assert!(!entries.iter().any(|e| e.starts_with("shorten:")));
}

// P1.7: the four-way guard matrix -- (present, name) -> (title,
// branch id): the ?? fold answers "" for BOTH the absent active and
// the nullish name; the branch id follows the presence gate ONLY.
#[test]
fn t7_guard_matrix() {
    let cases: Vec<(bool, Option<&str>, &str, &str)> = vec![
        (true, Some("x"), "x", "zen-little-window-open-in-space"),
        (true, Some(""), "", "zen-little-window-open-in-space"),
        (true, None, "", "zen-little-window-open-in-space"),
        (false, None, "", "zen-little-window-open-in-new-window"),
    ];
    for (present, name, want_title, want_id) in cases {
        let log = state();
        let (title, l10n) = run_port(present, name, &log);
        assert_eq!(title, want_title, "title for {present:?}/{name:?}");
        assert_eq!(l10n.unwrap().0, want_id, "id for {present:?}/{name:?}");
    }
}
