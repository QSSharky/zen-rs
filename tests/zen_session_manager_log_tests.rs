// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Canonical path — `log` is deliberately NOT flat re-exported (the
// zen:: glob collision with pgo_training's flat `log`, B121/B172
// precedent, same rule as Q2099).
use rewritten_rust::zen::sessionstore::zen_session_manager::log;
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn gated_off_is_silent() {
    // Observed contract (`ZenSessionManager.sys.mjs:123`): the
    // `lazy.gShouldLog` flag guard (:124) — when false, the emit
    // seam NEVER runs, whatever the args (probe `log:off`).
    let fired = Rc::new(RefCell::new(false));
    let marker = Rc::clone(&fired);
    log(false, &["x"], move |_| {
        *marker.borrow_mut() = true;
    });
    assert!(!*fired.borrow());
}

#[test]
fn empty_args_emit_prefix_only() {
    // Zero args: the payload is the VERBATIM prefix alone —
    // `console.debug("ZenSessionManager:")` with nothing spread
    // (probe `log:empty`).
    let got = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&got);
    log(true, &[], move |payload| {
        *sink.borrow_mut() = payload;
    });
    assert_eq!(*got.borrow(), vec!["ZenSessionManager:".to_string()]);
}

#[test]
fn single_arg_follows_the_prefix() {
    // One arg: prefix FIRST, then the arg as its own element
    // (probe `log:one`).
    let got = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&got);
    log(
        true,
        &["Session file path: /x/zen-sessions.jsonlz4"],
        move |payload| {
            *sink.borrow_mut() = payload;
        },
    );
    assert_eq!(
        *got.borrow(),
        vec![
            "ZenSessionManager:".to_string(),
            "Session file path: /x/zen-sessions.jsonlz4".to_string()
        ]
    );
}

#[test]
fn spread_preserves_argument_order() {
    // `...args` (:126) spreads in order — three args keep their
    // sequence after the prefix (probe `log:order`).
    let got = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&got);
    log(true, &["a", "b", "c"], move |payload| {
        *sink.borrow_mut() = payload;
    });
    assert_eq!(
        *got.borrow(),
        vec![
            "ZenSessionManager:".to_string(),
            "a".to_string(),
            "b".to_string(),
            "c".to_string()
        ]
    );
}

#[test]
fn empty_arg_still_spreads() {
    // An empty-string arg is a REAL element — not skipped, not
    // merged (probe `log:empty-arg`).
    let got = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&got);
    log(true, &[""], move |payload| {
        *sink.borrow_mut() = payload;
    });
    assert_eq!(
        *got.borrow(),
        vec!["ZenSessionManager:".to_string(), String::new()]
    );
}

#[test]
fn prefix_is_verbatim_with_trailing_colon() {
    // The prefix literal (:126) carries the trailing colon and NO
    // trailing space; prefix and args stay SEPARATE payload elements
    // — the port never space-joins (probe `log:colon` / `log:no-join`).
    let got = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&got);
    log(true, &["x"], move |payload| {
        *sink.borrow_mut() = payload;
    });
    let payload = got.borrow();
    assert_eq!(payload[0], "ZenSessionManager:");
    assert_eq!(payload[1], "x");
}

#[test]
fn adversarial_special_characters_stay_verbatim() {
    // Args with spaces, colons and slashes pass through untouched —
    // the port does not escape, trim or reformat (adversarial: the
    // real call-site shapes at :117 and :238).
    let got = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&got);
    log(
        true,
        &["Recovered data from backup file /x/y z.jsonlz4", "a: b"],
        move |payload| {
            *sink.borrow_mut() = payload;
        },
    );
    assert_eq!(
        *got.borrow(),
        vec![
            "ZenSessionManager:".to_string(),
            "Recovered data from backup file /x/y z.jsonlz4".to_string(),
            "a: b".to_string()
        ]
    );
}
