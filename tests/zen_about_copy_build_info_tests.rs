// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

// Clean-room port of `copyBuildInfo` (Q0403). Original
// `src/zen/about/zen-about.js:124-132`: ClipboardHelper.copyString (:125) ->
// hint.hidden = false (:127) -> clearTimeout(#copiedTimer) (:128) ->
// setTimeout(() => hint.hidden = true, kCopiedHintMs) (:129-131; kCopiedHintMs
// = 1500 at :24). Consumers: version click (:99-103, isCollapsed guard) and
// version keydown Enter/Space (:104-109). DOM hint/timer are unported
// dependencies -> seams.
use rewritten_rust::zen::about::{copy_build_info, COPIED_HINT_MS};

type CallbackSlot = Rc<RefCell<Option<Box<dyn FnOnce()>>>>;

fn witness() -> (Rc<RefCell<Vec<String>>>, CallbackSlot) {
    (
        Rc::new(RefCell::new(Vec::<String>::new())),
        Rc::new(RefCell::new(None)),
    )
}

fn seams(
    log: &Rc<RefCell<Vec<String>>>,
    slot: &CallbackSlot,
) -> (
    impl FnOnce(&str),
    impl Fn(&mut bool, bool),
    impl FnOnce(),
    impl FnOnce(u64, Box<dyn FnOnce()>),
) {
    // Witness seams: copy logs the payload verbatim; hidden transitions log;
    // clear logs; arm logs the delay and parks the callback for later firing.
    let l1 = log.clone();
    let l2 = log.clone();
    let l3 = log.clone();
    let l4 = log.clone();
    let parked = slot.clone();
    (
        move |info: &str| l1.borrow_mut().push(format!("copy:{info}")),
        move |hint: &mut bool, hidden: bool| {
            l2.borrow_mut().push(format!("hint_hidden:{hidden}"));
            *hint = hidden;
        },
        move || l3.borrow_mut().push("clear_timer".to_string()),
        move |ms: u64, callback: Box<dyn FnOnce()>| {
            l4.borrow_mut().push(format!("arm:{ms}"));
            *parked.borrow_mut() = Some(callback);
        },
    )
}

fn reference_sequence(info: &str) -> Vec<String> {
    // Independent reference: copy -> unhide -> clear -> arm(1500).
    vec![
        format!("copy:{info}"),
        "hint_hidden:false".to_string(),
        "clear_timer".to_string(),
        "arm:1500".to_string(),
    ]
}

#[test]
fn unit_copy_then_unhide_then_rearm() {
    let (log, slot) = witness();
    let (copy_string, set_hint_hidden, clear_timer, arm_timeout) = seams(&log, &slot);
    copy_build_info(
        "Zen 1.25 (x64)\nFirefox 142\nBuild ID 20261029120000",
        true,
        copy_string,
        set_hint_hidden,
        clear_timer,
        arm_timeout,
    );
    assert_eq!(
        *log.borrow(),
        reference_sequence("Zen 1.25 (x64)\nFirefox 142\nBuild ID 20261029120000")
    );
}

#[test]
fn unit_timer_callback_hides_hint_once() {
    let (log, slot) = witness();
    let (copy_string, set_hint_hidden, clear_timer, arm_timeout) = seams(&log, &slot);
    copy_build_info(
        "info",
        true,
        copy_string,
        set_hint_hidden,
        clear_timer,
        arm_timeout,
    );
    // The parked callback is the :129-131 arrow: hint.hidden = true.
    let callback = slot.borrow_mut().take().expect("armed callback");
    callback();
    assert_eq!(
        *log.borrow(),
        vec![
            "copy:info".to_string(),
            "hint_hidden:false".to_string(),
            "clear_timer".to_string(),
            "arm:1500".to_string(),
            "hint_hidden:true".to_string(),
        ]
    );
    // Taking the slot again yields None: the callback ran exactly once.
    assert!(slot.borrow().is_none());
}

#[test]
fn contract_pinned_literal_1500_and_order() {
    // Pinned: kCopiedHintMs = 1500 (:24, used at :131); statement order
    // :125 -> :127 -> :128 -> :129; each witness exactly once.
    assert_eq!(COPIED_HINT_MS, 1500);
    let (log, slot) = witness();
    let (copy_string, set_hint_hidden, clear_timer, arm_timeout) = seams(&log, &slot);
    copy_build_info(
        "x",
        false,
        copy_string,
        set_hint_hidden,
        clear_timer,
        arm_timeout,
    );
    let seq = log.borrow().clone();
    assert_eq!(seq, reference_sequence("x"));
    assert_eq!(seq.len(), 4);
    assert_eq!(seq[3], "arm:1500");
}

#[test]
fn edge_case_domain_build_info_verbatim() {
    // Domain: empty/unicode/newline/quote/huge payloads copied verbatim;
    // the sequence shape is input-independent.
    let long = "x".repeat(10_000);
    let infos = [
        "",
        "1.0",
        "Zen\nFirefox\nBuild ID",
        "quote'\"`\\",
        "ünïcödé-привет",
        "\u{1F600}",
        long.as_str(),
    ];
    for info in infos {
        let (log, slot) = witness();
        let (copy_string, set_hint_hidden, clear_timer, arm_timeout) = seams(&log, &slot);
        copy_build_info(
            info,
            true,
            copy_string,
            set_hint_hidden,
            clear_timer,
            arm_timeout,
        );
        assert_eq!(*log.borrow(), reference_sequence(info), "info {info:?}");
    }
}

#[test]
fn no_state_deterministic() {
    // The function keeps no state: 50 independent calls produce identical
    // blocks; a shared log accumulates exactly one block per call.
    let (log, slot) = witness();
    for round in 0..50 {
        let (copy_string, set_hint_hidden, clear_timer, arm_timeout) = seams(&log, &slot);
        copy_build_info(
            "det",
            true,
            copy_string,
            set_hint_hidden,
            clear_timer,
            arm_timeout,
        );
        assert_eq!(log.borrow().len(), (round + 1) * 4);
        slot.borrow_mut().take(); // fire-and-forget: the parked slot resets.
    }
    assert!(
        log.borrow()
            .iter()
            .filter(|entry| *entry == "hint_hidden:false")
            .count()
            == 50
    );
}

#[test]
fn behavioral_consumers_witness() {
    // Consumers: version click (:99-103) fires copyBuildInfo only when the
    // selection is collapsed; version keydown Enter/Space (:104-109) calls
    // preventDefault then copyBuildInfo. The guards live in the unported DOM
    // listeners; the port itself is stateless — each invocation yields a full
    // block (once/dedup semantics belong to the listener registry).
    let (log, slot) = witness();
    // Click consumer (:99-103): copy only while the selection is collapsed.
    let collapsed = false;
    if collapsed {
        let (copy_string, set_hint_hidden, clear_timer, arm_timeout) = seams(&log, &slot);
        copy_build_info(
            "click",
            true,
            copy_string,
            set_hint_hidden,
            clear_timer,
            arm_timeout,
        );
    }
    assert!(log.borrow().is_empty());
    let collapsed = true;
    if collapsed {
        let (copy_string, set_hint_hidden, clear_timer, arm_timeout) = seams(&log, &slot);
        copy_build_info(
            "click",
            true,
            copy_string,
            set_hint_hidden,
            clear_timer,
            arm_timeout,
        );
    }
    // Keydown consumer (:104-109): Enter/Space -> preventDefault + copy.
    for key in ["Enter", "a", " "] {
        if key == "Enter" || key == " " {
            let (copy_string, set_hint_hidden, clear_timer, arm_timeout) = seams(&log, &slot);
            copy_build_info(
                "key",
                true,
                copy_string,
                set_hint_hidden,
                clear_timer,
                arm_timeout,
            );
        }
    }
    slot.borrow_mut().take();
    // Both Enter and Space carry the same "key" payload (:107).
    let expected = reference_sequence("click")
        .into_iter()
        .chain(reference_sequence("key"))
        .chain(reference_sequence("key"))
        .collect::<Vec<String>>();
    assert_eq!(*log.borrow(), expected);
}

#[test]
fn adversarial_seam_panic_propagates_and_skips_rest() {
    // JS semantics: no try/catch at :124-132 — an exception from copyString
    // propagates and the hint/timer statements (:127-131) are skipped.
    use std::panic::{catch_unwind, AssertUnwindSafe};

    let (log, _slot) = witness();
    let log_final = log.clone();
    let l3 = log.clone();
    let l3b = l3.clone();
    let l4 = log.clone();
    let copy_string = move |info: &str| {
        log.borrow_mut().push(format!("copy:{info}"));
        panic!("copyString threw");
    };
    let set_hint_hidden = move |_: &mut bool, hidden: bool| {
        l3.borrow_mut().push(format!("hint_hidden:{hidden}"));
    };
    let clear_timer = move || l3b.borrow_mut().push("clear_timer".to_string());
    let arm_timeout = move |ms: u64, _cb: Box<dyn FnOnce()>| {
        l4.borrow_mut().push(format!("arm:{ms}"));
    };

    let result = catch_unwind(AssertUnwindSafe(move || {
        copy_build_info(
            "info",
            true,
            copy_string,
            set_hint_hidden,
            clear_timer,
            arm_timeout,
        );
    }));
    assert!(result.is_err());
    // Only the copy witness ran; hint (:127), clear (:128) and arm (:129)
    // never executed.
    assert_eq!(*log_final.borrow(), vec!["copy:info".to_string()]);
}
