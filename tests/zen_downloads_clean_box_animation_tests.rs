// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::downloads::{
    clean_box_animation, clean_box_animation_state, BoxAnimationElement, BoxAnimationState,
};

// Pins from probe b412_probe.js C1-C11 + I1 (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenDownloadAnimation.mjs:515 — the queue row Q1020 (exact line, no
// ranges). The sibling :526 call rides the BARE dispatch seam wired to
// the REAL clean_box_animation_state port (the integration pin I1).

fn state() -> BoxAnimationState {
    BoxAnimationState {
        element: Some(BoxAnimationElement),
        timeout_id: None,
        is_running: true,
    }
}

#[test]
fn unit_full_legs_ok() {
    // JS :516-526 — element + connected + remove Ok: is-connected ×1,
    // remove ×1, log ×0, sibling ×1 (C1 — the leg sequence).
    let log = Rc::new(RefCell::new(Vec::new()));
    let (l_ic, l_rm, l_log, l_cl) = (
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
    );
    let mut st = state();
    clean_box_animation(
        &mut st,
        move |_| {
            l_ic.borrow_mut().push("is-connected".to_owned());
            true
        },
        move |_| {
            l_rm.borrow_mut().push("remove".to_owned());
            Ok(())
        },
        move |m| l_log.borrow_mut().push(format!("log:{m}")),
        move |s| {
            l_cl.borrow_mut().push("sibling".to_owned());
            clean_box_animation_state(s, |_| {});
        },
    );
    assert_eq!(
        *log.borrow(),
        vec![
            "is-connected".to_owned(),
            "remove".to_owned(),
            "sibling".to_owned(),
        ]
    );
}

#[test]
fn unit_not_connected_skips_remove() {
    // JS :516 — the isConnected leg false → remove ×0, log ×0; the
    // sibling still fires (C2 — the guard skips the INNER leg only).
    let log = Rc::new(RefCell::new(Vec::new()));
    let (l_ic, l_rm, l_log, l_cl) = (
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
    );
    let mut st = state();
    clean_box_animation(
        &mut st,
        move |_| {
            l_ic.borrow_mut().push("is-connected".to_owned());
            false
        },
        move |_| {
            l_rm.borrow_mut().push("remove".to_owned());
            Ok(())
        },
        move |m| l_log.borrow_mut().push(format!("log:{m}")),
        move |_| l_cl.borrow_mut().push("sibling".to_owned()),
    );
    assert_eq!(
        *log.borrow(),
        vec!["is-connected".to_owned(), "sibling".to_owned()]
    );
}

#[test]
fn unit_remove_throw_logs_verbatim() {
    // JS :519-524 — the remove throw → the catch leg: the message
    // VERBATIM with the interpolation at the port (C3 — the tracker_ops
    // O10 precedent); the sibling still fires (C7 order).
    let log = Rc::new(RefCell::new(Vec::new()));
    let (l_rm, l_log, l_cl) = (Rc::clone(&log), Rc::clone(&log), Rc::clone(&log));
    let mut st = state();
    clean_box_animation(
        &mut st,
        |_| true,
        move |_| {
            l_rm.borrow_mut().push("remove".to_owned());
            Err("boom".to_owned())
        },
        move |m| l_log.borrow_mut().push(m),
        move |_| l_cl.borrow_mut().push("sibling".to_owned()),
    );
    assert_eq!(
        *log.borrow(),
        vec![
            "remove".to_owned(),
            "[nsZenDownloadAnimationElement] Error removing box animation element: boom".to_owned(),
            "sibling".to_owned(),
        ]
    );
}

#[test]
fn edge_null_element_short_circuits() {
    // JS :516 — the && short-circuit: the nullish element skips the
    // WHOLE inner leg INCLUDING the is-connected seam (C4); the sibling
    // fires (the :526 unconditional leg).
    let log = Rc::new(RefCell::new(Vec::new()));
    let (l_ic, l_rm, l_log, l_cl) = (
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
        Rc::clone(&log),
    );
    let mut st = BoxAnimationState {
        element: None,
        timeout_id: Some(3),
        is_running: true,
    };
    clean_box_animation(
        &mut st,
        move |_| {
            l_ic.borrow_mut().push("is-connected".to_owned());
            true
        },
        move |_| {
            l_rm.borrow_mut().push("remove".to_owned());
            Ok(())
        },
        move |m| l_log.borrow_mut().push(format!("log:{m}")),
        move |_| l_cl.borrow_mut().push("sibling".to_owned()),
    );
    assert_eq!(*log.borrow(), vec!["sibling".to_owned()]);
}

#[test]
fn unit_clean_state_always_fires() {
    // JS :526 — the sibling call is UNCONDITIONAL: it fires on every
    // leg (C5 — the count pin with a clearing sibling: the state ends
    // fully cleaned — the I1 wiring).
    let mut st = BoxAnimationState {
        element: Some(BoxAnimationElement),
        timeout_id: Some(11),
        is_running: true,
    };
    clean_box_animation(
        &mut st,
        |_| true,
        |_| Ok(()),
        |_| {},
        |s| clean_box_animation_state(s, |_| {}),
    );
    assert_eq!(st.element, None);
    assert_eq!(st.timeout_id, None);
    assert_eq!(st.is_running, false);
}

#[test]
fn unit_interp_string_rides_verbatim() {
    // JS :520-523 — the `${error}` interpolation: the caught value
    // (host-stringified — the welcome_ops P5c contract) rides into the
    // message VERBATIM (C6 — the object-stringification witness lives
    // probe-side; the Rust seam carries the String).
    let log = Rc::new(RefCell::new(Vec::new()));
    let l_log = Rc::clone(&log);
    let mut st = state();
    clean_box_animation(
        &mut st,
        |_| true,
        |_| Err("[object Object]".to_owned()),
        move |m| l_log.borrow_mut().push(m),
        |_| {},
    );
    assert_eq!(
        *log.borrow(),
        vec![
            "[nsZenDownloadAnimationElement] Error removing box animation element: [object Object]"
                .to_owned()
        ]
    );
}

#[test]
fn unit_log_precedes_sibling() {
    // JS :519-524 vs :526 — the order pin (C7): the log leg PRECEDES
    // the sibling call (adjacency — no leg between them).
    let log = Rc::new(RefCell::new(Vec::new()));
    let (l_log, l_cl) = (Rc::clone(&log), Rc::clone(&log));
    let mut st = state();
    clean_box_animation(
        &mut st,
        |_| true,
        |_| Err("x".to_owned()),
        move |_| l_log.borrow_mut().push("log".to_owned()),
        move |_| l_cl.borrow_mut().push("sibling".to_owned()),
    );
    assert_eq!(*log.borrow(), vec!["log".to_owned(), "sibling".to_owned()]);
}

#[test]
fn unit_element_identity_to_seams() {
    // JS :516/:518 — both the is-connected seam and the remove seam
    // receive THE state element (C8/C9 identity — the same carrier
    // value; the unit carrier makes identity structural).
    let seen = Rc::new(RefCell::new(0usize));
    let (s1, s2) = (Rc::clone(&seen), Rc::clone(&seen));
    let el = BoxAnimationElement;
    let mut st = BoxAnimationState {
        element: Some(el),
        timeout_id: None,
        is_running: false,
    };
    clean_box_animation(
        &mut st,
        move |e| {
            // The unit carrier: identity = the value itself (Copy).
            if e == &el {
                *s1.borrow_mut() += 1;
            }
            true
        },
        move |e| {
            if e == &el {
                *s2.borrow_mut() += 1;
            }
            Ok(())
        },
        |_| {},
        |_| {},
    );
    assert_eq!(*seen.borrow(), 2);
}

#[test]
fn unit_log_seam_message_only() {
    // QUIRK C10 (recorded NOT fixed): the JS console.error carries TWO
    // args (message, error); the Rust log seam carries the constructed
    // message ONLY (the seam type enforces one String) — the second arg
    // (redundant with the interpolation) rides host-side. Pin: the seam
    // fires ×1 with the full message.
    let log = Rc::new(RefCell::new(Vec::new()));
    let l_log = Rc::clone(&log);
    let mut st = state();
    clean_box_animation(
        &mut st,
        |_| true,
        |_| Err("e".to_owned()),
        move |m| l_log.borrow_mut().push(m),
        |_| {},
    );
    assert_eq!(log.borrow().len(), 1);
    assert_eq!(
        log.borrow()[0],
        "[nsZenDownloadAnimationElement] Error removing box animation element: e"
    );
}

#[test]
fn behavioral_stateless_double() {
    // C11 — the port is STATELESS: with a NON-clearing sibling seam the
    // element survives → the second call re-runs the FULL legs (the log
    // DOUBLES — no carried state).
    let log = Rc::new(RefCell::new(Vec::new()));
    let (l_log, l_cl) = (Rc::clone(&log), Rc::clone(&log));
    let mut st = state();
    let run = |st: &mut BoxAnimationState,
               l_log: &Rc<RefCell<Vec<String>>>,
               l_cl: &Rc<RefCell<Vec<String>>>| {
        clean_box_animation(
            st,
            |_| true,
            |_| Err("x".to_owned()),
            move |m| l_log.borrow_mut().push(m),
            move |_| l_cl.borrow_mut().push("sibling".to_owned()),
        );
    };
    run(&mut st, &l_log, &l_cl);
    run(&mut st, &l_log, &l_cl);
    assert_eq!(log.borrow().len(), 4);
    assert_eq!(
        log.borrow()[0],
        "[nsZenDownloadAnimationElement] Error removing box animation element: x"
    );
    assert_eq!(log.borrow()[1], "sibling");
    assert_eq!(
        log.borrow()[2],
        "[nsZenDownloadAnimationElement] Error removing box animation element: x"
    );
    assert_eq!(log.borrow()[3], "sibling");
}

#[test]
fn integration_sibling_wiring_full_cleanup() {
    // I1 — the sibling seam wired to the REAL clean_box_animation_state
    // port (the :526 wiring): the full cleanup lands (element/timeout/
    // running) + the timeout-clear seam fires with the carrier id.
    let log = Rc::new(RefCell::new(Vec::new()));
    let l_clear = Rc::clone(&log);
    let mut st = BoxAnimationState {
        element: Some(BoxAnimationElement),
        timeout_id: Some(11),
        is_running: true,
    };
    clean_box_animation(
        &mut st,
        |_| true,
        |_| Ok(()),
        |_| {},
        move |s| clean_box_animation_state(s, move |id| l_clear.borrow_mut().push(id)),
    );
    assert_eq!(st.element, None);
    assert_eq!(st.timeout_id, None);
    assert_eq!(st.is_running, false);
    assert_eq!(*log.borrow(), vec![11u64]);
}
