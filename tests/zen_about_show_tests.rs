// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

// Clean-room port of the private `#show` (Q0416). Original
// `src/zen/about/zen-about.js:387-411` (JSDoc :380-386): section unhidden +
// dataset.state (:388-390); text hidden = !textId, l10n set or element
// cleared (:392-399); #buttonAction = buttonId ? action : null (:402), button
// hidden/l10n (:403-406); classList.toggle("primary", primary) + focus when
// primary (:407-410). Consumers: onUpdateStatus states (:234/:272/:281/:288/
// :294/:308/:317/:320). The #buttonAction slot feeds the init_updater click
// listener (B069, :185-187). DOM elements and l10n are unported dependencies
// -> seams.
use rewritten_rust::zen::about::{show, ShowOptions};

type Action = Option<Box<dyn FnMut() + 'static>>;

fn witness() -> Rc<RefCell<Vec<String>>> {
    Rc::new(RefCell::new(Vec::<String>::new()))
}

fn seams(
    log: &Rc<RefCell<Vec<String>>>,
) -> (
    impl FnOnce(&mut (), bool),
    impl FnOnce(&mut (), &str),
    impl FnOnce(&mut (), bool),
    impl FnOnce(&mut (), &str, &String),
    impl FnOnce(&mut ()),
    impl FnOnce(&mut (), bool),
    impl FnOnce(&mut (), &str),
    impl FnOnce(&mut (), bool),
    impl FnOnce(&mut ()),
) {
    // Witness seams: every DOM operation appends one entry to the shared log.
    let l1 = log.clone();
    let l2 = log.clone();
    let l3 = log.clone();
    let l4 = log.clone();
    let l5 = log.clone();
    let l6 = log.clone();
    let l7 = log.clone();
    let l8 = log.clone();
    let l9 = log.clone();
    (
        move |_: &mut (), hidden: bool| l1.borrow_mut().push(format!("section_hidden:{hidden}")),
        move |_: &mut (), state: &str| l2.borrow_mut().push(format!("section_state:{state}")),
        move |_: &mut (), hidden: bool| l3.borrow_mut().push(format!("text_hidden:{hidden}")),
        move |_: &mut (), id: &str, args: &String| {
            l4.borrow_mut().push(format!("text_l10n:{id}:{args}"))
        },
        move |_: &mut ()| l5.borrow_mut().push("text_cleared".to_string()),
        move |_: &mut (), hidden: bool| l6.borrow_mut().push(format!("button_hidden:{hidden}")),
        move |_: &mut (), id: &str| l7.borrow_mut().push(format!("button_l10n:{id}")),
        move |_: &mut (), primary: bool| l8.borrow_mut().push(format!("primary_toggled:{primary}")),
        move |_: &mut ()| l9.borrow_mut().push("button_focused".to_string()),
    )
}

#[allow(clippy::too_many_arguments)]
fn run(
    log: &Rc<RefCell<Vec<String>>>,
    state: &str,
    text_id: Option<&str>,
    text_args: &str,
    button_id: Option<&str>,
    action: Action,
    primary: bool,
    button_action: &mut Action,
) {
    let (
        set_section_hidden,
        set_section_state,
        set_text_hidden,
        set_text_l10n,
        clear_text,
        set_button_hidden,
        set_button_l10n,
        toggle_primary,
        focus_button,
    ) = seams(log);
    let mut section = ();
    let mut text = ();
    let mut button = ();
    let args = text_args.to_string();
    show(
        state,
        ShowOptions {
            text_id,
            text_args: &args,
            button_id,
            action,
            primary,
        },
        &mut section,
        set_section_hidden,
        set_section_state,
        &mut text,
        set_text_hidden,
        set_text_l10n,
        clear_text,
        &mut button,
        button_action,
        set_button_hidden,
        set_button_l10n,
        toggle_primary,
        focus_button,
    );
}

fn reference_sequence(
    state: &str,
    text_id: Option<&str>,
    text_args: &str,
    button_id: Option<&str>,
    primary: bool,
) -> Vec<String> {
    // Independent reference mirroring :388-410; JS string truthiness: only
    // "" is falsy. The #buttonAction assignment (:402) logs nothing — it is
    // observed through the slot.
    let mut seq = Vec::new();
    seq.push("section_hidden:false".to_string());
    seq.push(format!("section_state:{state}"));
    let text_present = matches!(text_id, Some(value) if !value.is_empty());
    seq.push(format!("text_hidden:{}", !text_present));
    if text_present {
        seq.push(format!(
            "text_l10n:{}:{text_args}",
            text_id.expect("present")
        ));
    } else {
        seq.push("text_cleared".to_string());
    }
    let button_present = matches!(button_id, Some(value) if !value.is_empty());
    seq.push(format!("button_hidden:{}", !button_present));
    if button_present {
        seq.push(format!("button_l10n:{}", button_id.expect("present")));
    }
    seq.push(format!("primary_toggled:{primary}"));
    if primary {
        seq.push("button_focused".to_string());
    }
    seq
}

fn action_witness(log: &Rc<RefCell<Vec<String>>>) -> Action {
    let log = log.clone();
    Some(Box::new(move || {
        log.borrow_mut().push("action_body".to_string())
    }))
}

#[test]
fn unit_full_show_all_present() {
    let log = witness();
    let mut button_action = None;
    let action = action_witness(&log);
    run(
        &log,
        "checking",
        Some("zen-about-update-checking"),
        "args-token",
        Some("zen-about-update-button"),
        action,
        true,
        &mut button_action,
    );
    assert_eq!(
        *log.borrow(),
        vec![
            "section_hidden:false".to_string(),
            "section_state:checking".to_string(),
            "text_hidden:false".to_string(),
            "text_l10n:zen-about-update-checking:args-token".to_string(),
            "button_hidden:false".to_string(),
            "button_l10n:zen-about-update-button".to_string(),
            "primary_toggled:true".to_string(),
            "button_focused".to_string(),
        ]
    );
    // :402: buttonId present -> #buttonAction = action; firing it works.
    assert!(button_action.is_some());
    button_action.as_mut().expect("action")();
    assert_eq!(
        log.borrow().last().expect("entry"),
        &"action_body".to_string()
    );
}

#[test]
fn unit_falsy_text_id_domain() {
    // JS truthiness (:393-399): undefined/null/"" are falsy -> text hidden +
    // element cleared; a non-empty id -> visible + l10n.
    let cases: Vec<(Option<&str>, Vec<String>)> = vec![
        (
            None,
            vec![
                "section_hidden:false".to_string(),
                "section_state:s".to_string(),
                "text_hidden:true".to_string(),
                "text_cleared".to_string(),
                "button_hidden:true".to_string(),
                "primary_toggled:false".to_string(),
            ],
        ),
        (
            Some(""),
            vec![
                "section_hidden:false".to_string(),
                "section_state:s".to_string(),
                "text_hidden:true".to_string(),
                "text_cleared".to_string(),
                "button_hidden:true".to_string(),
                "primary_toggled:false".to_string(),
            ],
        ),
        (
            Some("id-x"),
            vec![
                "section_hidden:false".to_string(),
                "section_state:s".to_string(),
                "text_hidden:false".to_string(),
                "text_l10n:id-x:a".to_string(),
                "button_hidden:true".to_string(),
                "primary_toggled:false".to_string(),
            ],
        ),
    ];
    for (text_id, expected) in cases {
        let log = witness();
        let mut button_action = None;
        run(
            &log,
            "s",
            text_id,
            "a",
            None,
            None,
            false,
            &mut button_action,
        );
        assert_eq!(*log.borrow(), expected, "text_id {text_id:?}");
    }
}

#[test]
fn unit_button_action_assignment_domain() {
    // :402: #buttonAction = buttonId ? action : null. Quirk: buttonId present
    // with a nullish action assigns undefined (JS), modeled as None — the
    // init_updater consumer (?.(), B069) treats undefined and null alike.
    let mut button_action: Action = None;
    let cases: Vec<(Option<&str>, bool, bool)> = vec![
        (Some("b"), true, true),   // action assigned
        (Some("b"), false, false), // undefined -> None
        (None, true, false),       // null (action discarded)
        (None, false, false),      // null
    ];
    for (button_id, has_action, expect_some) in cases {
        button_action = None;
        let log = witness();
        let action = if has_action {
            action_witness(&log)
        } else {
            None
        };
        run(
            &log,
            "s",
            None,
            "a",
            button_id,
            action,
            false,
            &mut button_action,
        );
        assert_eq!(
            button_action.is_some(),
            expect_some,
            "button_id {button_id:?} has_action {has_action}"
        );
        let seq = log.borrow().clone();
        let expected = reference_sequence("s", None, "a", button_id, false);
        assert_eq!(seq, expected);
    }
}

#[test]
fn contract_pinned_order_and_literals() {
    // Pinned statement order: :389 -> :390 -> :393 -> :395 -> :402 (slot,
    // silent) -> :403 -> :405 -> :407 -> :409; toggle receives the primary
    // flag verbatim (the "primary" class literal lives in the host seam);
    // JS has no try/catch — a throwing seam propagates and skips the rest.
    use std::panic::{catch_unwind, AssertUnwindSafe};

    let log = witness();
    let mut button_action = None;
    run(
        &log,
        "ready",
        Some("t"),
        "a",
        Some("b"),
        None,
        true,
        &mut button_action,
    );
    let seq = log.borrow().clone();
    assert_eq!(
        seq,
        vec![
            "section_hidden:false".to_string(),
            "section_state:ready".to_string(),
            "text_hidden:false".to_string(),
            "text_l10n:t:a".to_string(),
            "button_hidden:false".to_string(),
            "button_l10n:b".to_string(),
            "primary_toggled:true".to_string(),
            "button_focused".to_string(),
        ]
    );
    // Panic in the section-state seam (:390): everything after is skipped.
    let log2 = witness();
    let l1 = log2.clone();
    let throwing_state = move |_: &mut (), state: &str| {
        l1.borrow_mut().push(format!("section_state:{state}"));
        panic!("dataset write threw");
    };
    let l2 = log2.clone();
    let ok_hidden =
        move |_: &mut (), hidden: bool| l2.borrow_mut().push(format!("section_hidden:{hidden}"));
    let mut section = ();
    let mut text = ();
    let mut button = ();
    let mut slot = None;
    let result = catch_unwind(AssertUnwindSafe(move || {
        show(
            "s",
            ShowOptions {
                text_id: Some("t"),
                text_args: &"a".to_string(),
                button_id: None,
                action: None,
                primary: true,
            },
            &mut section,
            ok_hidden,
            throwing_state,
            &mut text,
            unreachable_text_seam(),
            unreachable_text_l10n(),
            unreachable_clear(),
            &mut button,
            &mut slot,
            unreachable_button_seam(),
            unreachable_button_l10n(),
            unreachable_toggle(),
            unreachable_focus(),
        );
    }));
    assert!(result.is_err());
    assert_eq!(
        *log2.borrow(),
        vec![
            "section_hidden:false".to_string(),
            "section_state:s".to_string()
        ]
    );
}

fn unreachable_text_seam() -> impl FnOnce(&mut (), bool) {
    move |_: &mut (), _| unreachable!("text seam must not run")
}
fn unreachable_text_l10n() -> impl FnOnce(&mut (), &str, &String) {
    move |_: &mut (), _, _| unreachable!("text l10n must not run")
}
fn unreachable_clear() -> impl FnOnce(&mut ()) {
    move |_: &mut ()| unreachable!("clear must not run")
}
fn unreachable_button_seam() -> impl FnOnce(&mut (), bool) {
    move |_: &mut (), _| unreachable!("button seam must not run")
}
fn unreachable_button_l10n() -> impl FnOnce(&mut (), &str) {
    move |_: &mut (), _| unreachable!("button l10n must not run")
}
fn unreachable_toggle() -> impl FnOnce(&mut (), bool) {
    move |_: &mut (), _| unreachable!("toggle must not run")
}
fn unreachable_focus() -> impl FnOnce(&mut ()) {
    move |_: &mut ()| unreachable!("focus must not run")
}

#[test]
fn edge_case_domain_vs_reference() {
    // Full matrix: text_id x button_id x primary x action presence vs the
    // independent reference; injection-style payloads pass through verbatim.
    let text_ids: Vec<Option<&str>> = vec![
        None,
        Some(""),
        Some("zen-about-update-available"),
        Some("<script>alert(1)</script>"),
        Some("quote'\"`\\-id"),
    ];
    let button_ids: Vec<Option<&str>> = vec![
        None,
        Some(""),
        Some("zen-about-update-button"),
        Some("0;--;DROP"),
        Some("newline\n\tid"),
    ];
    for text_id in &text_ids {
        for button_id in &button_ids {
            for primary in [false, true] {
                for has_action in [false, true] {
                    let log = witness();
                    let mut button_action = None;
                    let action = if has_action {
                        action_witness(&log)
                    } else {
                        None
                    };
                    run(
                        &log,
                        "available",
                        *text_id,
                        "args",
                        *button_id,
                        action,
                        primary,
                        &mut button_action,
                    );
                    let expected =
                        reference_sequence("available", *text_id, "args", *button_id, primary);
                    assert_eq!(
                        *log.borrow(),
                        expected,
                        "text_id {text_id:?} button_id {button_id:?}"
                    );
                    let button_present = matches!(button_id, Some(value) if !value.is_empty());
                    assert_eq!(
                        button_action.is_some(),
                        button_present && has_action,
                        "text_id {text_id:?} button_id {button_id:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn no_state_deterministic() {
    // The function keeps no state: repeated calls with the same input yield
    // identical sequences; the #buttonAction slot is overwritten per call.
    let log = witness();
    let mut button_action = None;
    for round in 0..30 {
        button_action = None;
        let action = action_witness(&log);
        run(
            &log,
            "downloading",
            Some("t-id"),
            "args",
            Some("b-id"),
            action,
            true,
            &mut button_action,
        );
        assert_eq!(
            &log.borrow()[round * 8..(round + 1) * 8],
            reference_sequence("downloading", Some("t-id"), "args", Some("b-id"), true),
            "round {round}"
        );
        assert!(button_action.is_some());
    }
    assert_eq!(log.borrow().len(), 30 * 8);
}

#[test]
fn behavioral_family_button_action_witness() {
    // Family pin (B069 init_updater, :185-187): the click listener reads the
    // CURRENT #buttonAction at click time (?.()). show assigns the slot
    // (:402); a re-show without buttonId nulls it — later clicks no-op.
    let log = witness();
    let mut button_action: Action = None;
    // init_updater-style click: reads the CURRENT #buttonAction at click
    // time, never consumes it (a parameter, so no borrow conflict with run).
    let click = |slot: &mut Action| {
        if let Some(action) = slot.as_mut() {
            action();
        }
    };
    click(&mut button_action); // nothing assigned yet: no-op.
    assert!(log.borrow().is_empty());
    run(
        &log,
        "available",
        None,
        "a",
        Some("b-id"),
        action_witness(&log),
        false,
        &mut button_action,
    );
    click(&mut button_action);
    click(&mut button_action); // the action stays assigned — repeated clicks fire repeatedly.
    assert_eq!(
        log.borrow()
            .iter()
            .filter(|entry| *entry == "action_body")
            .count(),
        2
    );
    // Re-show without buttonId: #buttonAction = null (:402) -> clicks no-op.
    run(
        &log,
        "ready",
        None,
        "a",
        None,
        None,
        false,
        &mut button_action,
    );
    let before = log.borrow().len();
    click(&mut button_action);
    assert_eq!(log.borrow().len(), before);
    assert!(button_action.is_none());
}

// ---------------------------------------------------------------------------
// RETRO (P4, GOAL §3 step 3): per-branch unit tests — one `branch_<case>` per
// independent decision inside `show` (:388-410). The three decisions (is the
// text id present?, is the button id present?, is primary?) are isolated
// here; the full-sequence reference is exercised by the tests above.
// ---------------------------------------------------------------------------

#[test]
fn branch_text_present() {
    let log = witness();
    let mut button_action = None;
    run(
        &log,
        "st",
        Some("tid"),
        "targs",
        None,
        None,
        false,
        &mut button_action,
    );
    let l = log.borrow();
    assert!(l.contains(&"text_hidden:false".to_string()), "text shown");
    assert!(
        l.contains(&"text_l10n:tid:targs".to_string()),
        "l10n set with the args"
    );
    assert!(
        !l.contains(&"text_cleared".to_string()),
        "element not cleared"
    );
}

#[test]
fn branch_text_absent() {
    let log = witness();
    let mut button_action = None;
    run(
        &log,
        "st",
        None,
        "targs",
        None,
        None,
        false,
        &mut button_action,
    );
    let l = log.borrow();
    assert!(l.contains(&"text_hidden:true".to_string()), "text hidden");
    assert!(l.contains(&"text_cleared".to_string()), "element cleared");
    assert!(
        !l.iter().any(|e| e.starts_with("text_l10n:")),
        "no l10n call on the absent branch"
    );
}

#[test]
fn branch_button_present() {
    let log = witness();
    let mut button_action: Action = None;
    run(
        &log,
        "st",
        None,
        "a",
        Some("bid"),
        action_witness(&log),
        false,
        &mut button_action,
    );
    let l = log.borrow();
    assert!(
        l.contains(&"button_hidden:false".to_string()),
        "button shown"
    );
    assert!(l.contains(&"button_l10n:bid".to_string()), "l10n set");
    assert!(button_action.is_some(), ":402 slot assigned the action");
}

#[test]
fn branch_button_absent() {
    let log = witness();
    let mut button_action: Action = None;
    run(&log, "st", None, "a", None, None, false, &mut button_action);
    let l = log.borrow();
    assert!(
        l.contains(&"button_hidden:true".to_string()),
        "button hidden"
    );
    assert!(
        !l.iter().any(|e| e.starts_with("button_l10n:")),
        "no l10n call on the absent branch"
    );
    assert!(button_action.is_none(), ":402 slot nulled");
}

#[test]
fn branch_primary_focus() {
    let log = witness();
    let mut button_action = None;
    run(&log, "st", None, "a", None, None, true, &mut button_action);
    let l = log.borrow();
    assert!(l.contains(&"primary_toggled:true".to_string()));
    assert!(l.contains(&"button_focused".to_string()), "primary focuses");
}

#[test]
fn branch_primary_no_focus() {
    let log = witness();
    let mut button_action = None;
    run(&log, "st", None, "a", None, None, false, &mut button_action);
    let l = log.borrow();
    assert!(l.contains(&"primary_toggled:false".to_string()));
    assert!(
        !l.contains(&"button_focused".to_string()),
        "non-primary does not focus"
    );
}
