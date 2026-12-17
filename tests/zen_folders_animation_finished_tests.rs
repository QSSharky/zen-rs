// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#animationFinished(folder)` —
// `src/zen/folders/ZenFolders.mjs:589` (Q1139 — size 14): the
// method — `return new Promise(resolve => { ...executor body...
// })`; the port DELEGATES to the sibling executor port (the
// B149 family-composition precedent). Pins from probe
// b150_probe.js P1–P7 (Node v24 host-language reimplementation;
// NOT original-code runs). Citation: ZenFolders.mjs:589 — the
// queue row Q1139 (exact line, no ranges); the sibling executor
// row Q1140 (:590) is cross-referenced by the family pin.
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::animation_finished;
use rewritten_rust::zen::folders::folders_ops::promise;

/// Wire the four seams + the capture slot; `fire` decides
/// whether the host fires the listener with `event` — the
/// METHOD port.
fn run_method(folder: u64, event: u64, target: u64, fire: bool, log: &Rc<RefCell<Vec<String>>>) {
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    let l3 = Rc::clone(log);
    let l4 = Rc::clone(log);
    let captured: Rc<RefCell<Option<Box<dyn FnOnce(u64)>>>> = Rc::new(RefCell::new(None));
    let cap = Rc::clone(&captured);
    animation_finished(
        folder,
        move |f, t, listener| {
            l1.borrow_mut().push(format!("add:{f}:{t}"));
            *cap.borrow_mut() = Some(listener);
        },
        move |e| {
            l2.borrow_mut().push(format!("target:{e}"));
            target
        },
        move |f, t| {
            l3.borrow_mut().push(format!("remove:{f}:{t}"));
        },
        move || {
            l4.borrow_mut().push("resolve".to_string());
        },
    );
    if fire {
        if let Some(listener) = captured.borrow_mut().take() {
            listener(event);
        }
    }
}

/// The SAME harness — the EXECUTOR port (the family pin's
/// comparison side).
fn run_executor(folder: u64, event: u64, target: u64, fire: bool, log: &Rc<RefCell<Vec<String>>>) {
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    let l3 = Rc::clone(log);
    let l4 = Rc::clone(log);
    let captured: Rc<RefCell<Option<Box<dyn FnOnce(u64)>>>> = Rc::new(RefCell::new(None));
    let cap = Rc::clone(&captured);
    promise(
        folder,
        move |f, t, listener| {
            l1.borrow_mut().push(format!("add:{f}:{t}"));
            *cap.borrow_mut() = Some(listener);
        },
        move |e| {
            l2.borrow_mut().push(format!("target:{e}"));
            target
        },
        move |f, t| {
            l3.borrow_mut().push(format!("remove:{f}:{t}"));
        },
        move || {
            l4.borrow_mut().push("resolve".to_string());
        },
    );
    if fire {
        if let Some(listener) = captured.borrow_mut().take() {
            listener(event);
        }
    }
}

/// Independent reference — a different shape producing the
/// expected record (the method adds NOTHING beyond the wrapper).
fn reference(folder: u64, event: u64, target: u64, fire: bool) -> Vec<String> {
    let mut log = vec![format!("add:{folder}:TabGroupAnimationComplete")];
    if fire {
        log.push(format!("target:{event}"));
        if target == folder {
            log.push(format!("remove:{folder}:TabGroupAnimationComplete"));
            log.push("resolve".to_string());
        }
    }
    log
}

#[test]
fn unit_registration_literal_no_fire() {
    // P1 (via the method): the registration — folder + the
    // VERBATIM type literal; no fire → no further effects.
    let log = Rc::new(RefCell::new(Vec::new()));
    run_method(7, 99, 7, false, &log);
    assert_eq!(
        *log.borrow(),
        vec!["add:7:TabGroupAnimationComplete".to_string()]
    );
}

#[test]
fn unit_target_match_remove_then_resolve() {
    // P2 (via the method): match → remove THEN resolve (order).
    let log = Rc::new(RefCell::new(Vec::new()));
    run_method(7, 5, 7, true, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "add:7:TabGroupAnimationComplete".to_string(),
            "target:5".to_string(),
            "remove:7:TabGroupAnimationComplete".to_string(),
            "resolve".to_string(),
        ]
    );
}

#[test]
fn unit_target_mismatch_ignored() {
    // P3 (via the method): mismatch → ignored; the listener
    // STAYS registered (no remove/resolve).
    let log = Rc::new(RefCell::new(Vec::new()));
    run_method(7, 99, 42, true, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "add:7:TabGroupAnimationComplete".to_string(),
            "target:99".to_string()
        ]
    );
}

#[test]
fn unit_family_composition_identical_to_executor() {
    // P6 (THE family pin): the method and the executor produce
    // the IDENTICAL record for every scenario (the JS method
    // body IS the Promise wrapper around the executor — the
    // delegation is faithful).
    let scenarios = [
        (7, 5, 7, true),
        (7, 99, 42, true),
        (3, 1, 3, false),
        (0, 0, 0, true),
    ];
    for (folder, event, target, fire) in scenarios {
        let log_method = Rc::new(RefCell::new(Vec::new()));
        let log_executor = Rc::new(RefCell::new(Vec::new()));
        run_method(folder, event, target, fire, &log_method);
        run_executor(folder, event, target, fire, &log_executor);
        assert_eq!(
            *log_method.borrow(),
            *log_executor.borrow(),
            "scenario {folder}/{event}/{target}/{fire}"
        );
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The matrix (folder × event × target × fire) against the
    // independent reference.
    for folder in [1, 7] {
        for event in [1, 2, 99] {
            for target in [1, 7, 99] {
                for fire in [false, true] {
                    let log = Rc::new(RefCell::new(Vec::new()));
                    run_method(folder, event, target, fire, &log);
                    assert_eq!(
                        *log.borrow(),
                        reference(folder, event, target, fire),
                        "folder={folder} event={event} target={target} fire={fire}"
                    );
                }
            }
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 runs — the identical record each time (both fire
    // shapes).
    let want_fired = reference(7, 5, 7, true);
    let want_plain = reference(7, 5, 7, false);
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run_method(7, 5, 7, true, &log);
        assert_eq!(*log.borrow(), want_fired, "i={i}");
        let log2 = Rc::new(RefCell::new(Vec::new()));
        run_method(7, 5, 7, false, &log2);
        assert_eq!(*log2.borrow(), want_plain, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // The handles are OPAQUE — u64::MAX folder + event + target
    // travel verbatim through the method's seams.
    let log = Rc::new(RefCell::new(Vec::new()));
    run_method(u64::MAX, u64::MAX, u64::MAX, true, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            format!("add:{}:TabGroupAnimationComplete", u64::MAX),
            format!("target:{}", u64::MAX),
            format!("remove:{}:TabGroupAnimationComplete", u64::MAX),
            "resolve".to_string(),
        ]
    );
}
