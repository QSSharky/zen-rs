// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: the `Promise` executor of
// `#animationFinished` — `src/zen/folders/ZenFolders.mjs:590`
// (Q1140 — size 7): the registration + the port-owned listener
// body (target mismatch → ignore; match → remove THEN resolve).
// Pins from probe b150_probe.js P1–P5 (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenFolders.mjs:590 — the queue row Q1140 (exact line, no
// ranges). MODULE-PATH import (the B145/B146/B148 precedent: a
// `promise` is already re-exported from mods via the zen glob —
// no folders-level re-export).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::folders_ops::promise;

/// Wire the four seams + the capture slot; `fire` decides
/// whether the host fires the listener with `event`.
fn run(folder: u64, event: u64, target: u64, fire: bool, log: &Rc<RefCell<Vec<String>>>) {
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
/// expected record.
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
    // P1: the executor registers the listener — folder + the
    // VERBATIM type literal; a non-fired listener produces NO
    // further effects.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(7, 99, 7, false, &log);
    assert_eq!(
        *log.borrow(),
        vec!["add:7:TabGroupAnimationComplete".to_string()]
    );
}

#[test]
fn unit_target_match_remove_then_resolve() {
    // P2: a MATCHING event → removeEventListener THEN resolve()
    // (the ORDER is the pin; both literals verbatim).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(7, 5, 7, true, &log);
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
    // P3: a MISMATCHING event → ignored — remove/resolve NEVER
    // fire; the listener STAYS registered (no {once: true}).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(7, 99, 42, true, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "add:7:TabGroupAnimationComplete".to_string(),
            "target:99".to_string()
        ]
    );
}

#[test]
fn unit_remove_type_equals_add_type() {
    // P4: the remove type literal EQUALS the add type (the SAME
    // string — the port owns both verbatim).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(3, 1, 3, true, &log);
    let rec = log.borrow().clone();
    let add = rec.iter().find(|e| e.starts_with("add:")).expect("add");
    let remove = rec
        .iter()
        .find(|e| e.starts_with("remove:"))
        .expect("remove");
    let add_type: Vec<&str> = add.split(':').collect();
    let remove_type: Vec<&str> = remove.split(':').collect();
    assert_eq!(add_type[2], remove_type[2]);
    assert_eq!(add_type[2], "TabGroupAnimationComplete");
}

#[test]
fn unit_resolve_fires_exactly_once_per_match() {
    // P5: one matching fire → EXACTLY ONE resolve (a second
    // resolve would need a re-registration — the host's concern).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(5, 2, 5, true, &log);
    let resolves = log
        .borrow()
        .iter()
        .filter(|e| e.as_str() == "resolve")
        .count();
    assert_eq!(resolves, 1);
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
                    run(folder, event, target, fire, &log);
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
        run(7, 5, 7, true, &log);
        assert_eq!(*log.borrow(), want_fired, "i={i}");
        let log2 = Rc::new(RefCell::new(Vec::new()));
        run(7, 5, 7, false, &log2);
        assert_eq!(*log2.borrow(), want_plain, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // The handles are OPAQUE — u64::MAX folder + event + target
    // travel verbatim (identities, never arithmetic).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(u64::MAX, u64::MAX, u64::MAX, true, &log);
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
