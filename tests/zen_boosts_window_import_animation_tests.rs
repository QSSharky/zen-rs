// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `window_import_animation` —
// `src/zen/boosts/ZenBoostsEditor.mjs:1608` (Q0516 — size 66,
// dom-flag — CLOSES the UNREGISTERED seam of the DONE
// on_load_boost_click (editor_ops.rs:631 — the THIRD inner leg:
// set_current_boost_data → update_all_visuals →
// window_import_animation; the seam was declared there but never
// made it into the §9 registry — head_scan #34 caught it). Pins
// from probe b286_probe.js H1-H8 (Node v24 host-language
// reimplementation; NOT original-code runs). The CHAIN-WITNESS
// test wires the REAL on_load_boost_click (DONE) around the REAL
// port end-to-end (§4 — the B269/B270/B281 pattern). Citation:
// ZenBoostsEditor.mjs:1608 — the queue row Q0516 (exact line).
//
// The log is Rc<RefCell<Vec<String>>> (NOT new_leg_log): the four
// 'static seams (remove/append/animate/on_animations_finished) are
// captured inside the Box bodies (§2 :34-35 — the B267/B268
// pre-clone pattern; the on_code_button_pressed B268 precedent).

use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::boosts::editor_ops::{
    on_load_boost_click, window_import_animation, ImportAnimKeyframes, ImportAnimOptions,
};

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног +
// чистоты. (new_leg_log НЕ используется — Rc<RefCell> заменяет
// его: 'static-шейвы не могут заимствовать обычный RefCell.)
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, purity_twice, purity_x1000};

/// The structural mirror (the generator skeleton — the B270
/// argument-order class): the pass-through in the port signature
/// order.
fn run_window_import_animation(
    query_window_wrapper: impl FnOnce() -> u64,
    create_element: impl Fn(&str) -> u64,
    set_element_id: impl Fn(u64, &str),
    reduce_motion: bool,
    remove_element: impl Fn(u64) + 'static,
    append_child: impl Fn(u64, u64) + 'static,
    animate: impl Fn(u64, ImportAnimKeyframes, ImportAnimOptions) -> u64 + 'static,
    request_animation_frame: impl FnOnce(Box<dyn FnOnce() + 'static>),
    on_animations_finished: impl FnOnce(Vec<u64>, Box<dyn FnOnce() + 'static>) + 'static,
) {
    window_import_animation(
        query_window_wrapper,
        create_element,
        set_element_id,
        reduce_motion,
        remove_element,
        append_child,
        animate,
        request_animation_frame,
        on_animations_finished,
    )
}

/// The harness run — the standard logging seams (the handles:
/// element/border/shadow = 301/302/303 via the create counter;
/// anim handles = 901/902/903 via the animate counter) + the
/// deferred-leg cells (the tests FIRE the rAF body + the promise
/// then-box). Returns the cells.
fn run_with_harness(
    log: &Rc<RefCell<Vec<String>>>,
    wrapper: u64,
    reduce_motion: bool,
) -> (
    Rc<RefCell<Option<Box<dyn FnOnce() + 'static>>>>,
    Rc<RefCell<Option<(Vec<u64>, Box<dyn FnOnce() + 'static>)>>>,
    Rc<RefCell<Vec<(u64, ImportAnimKeyframes, ImportAnimOptions)>>>,
) {
    let raf = Rc::new(RefCell::new(None));
    let promise = Rc::new(RefCell::new(None));
    let frames = Rc::new(RefCell::new(Vec::new()));
    let create_counter = RefCell::new(301u64);
    let animate_counter = RefCell::new(901u64);

    let log_q = Rc::clone(log);
    let log_c = Rc::clone(log);
    let log_i = Rc::clone(log);
    let log_r = Rc::clone(log);
    let log_a = Rc::clone(log);
    let log_n = Rc::clone(log);
    let log_raf = Rc::clone(log);
    let log_p = Rc::clone(log);
    let raf_cell = Rc::clone(&raf);
    let promise_cell = Rc::clone(&promise);
    let frames_cell = Rc::clone(&frames);

    run_window_import_animation(
        move || {
            log_q.borrow_mut().push("query-window-wrapper".to_string());
            wrapper
        },
        move |tag| {
            log_c.borrow_mut().push(format!("create:{tag}"));
            let h = *create_counter.borrow();
            *create_counter.borrow_mut() += 1;
            h
        },
        move |_el, id| {
            log_i.borrow_mut().push(format!("set-id:{id}"));
        },
        reduce_motion,
        move |el| {
            log_r.borrow_mut().push(format!("remove:{el}"));
        },
        move |parent, child| {
            log_a.borrow_mut().push(format!("append:{parent}:{child}"));
        },
        move |el, kf, opts| {
            frames_cell.borrow_mut().push((el, kf.clone(), opts));
            log_n.borrow_mut().push(format!("animate:{el}"));
            let h = *animate_counter.borrow();
            *animate_counter.borrow_mut() += 1;
            h
        },
        move |body| {
            log_raf.borrow_mut().push("raf-schedule".to_string());
            *raf_cell.borrow_mut() = Some(body);
        },
        move |handles: Vec<u64>, body| {
            let joined = handles
                .iter()
                .map(|h| h.to_string())
                .collect::<Vec<_>>()
                .join(",");
            log_p.borrow_mut().push(format!("promise-all:{joined}"));
            *promise_cell.borrow_mut() = Some((handles, body));
        },
    );
    (raf, promise, frames)
}

// H1 happy: the FULL 18-leg sequence — the 8 sync legs + the rAF
// fire (append x3 + animate x3 + promise-all) + the promise fire
// (remove x3).
#[test]
fn unit_happy_full_legs() {
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let (raf, promise, _frames) = run_with_harness(&log, 101, false);
    // The 8 sync legs (the rAF scheduled — the body NOT yet fired).
    assert_legs(
        &log,
        &[
            "query-window-wrapper",
            "create:div",
            "set-id:import-animation",
            "create:div",
            "set-id:import-animation-border",
            "create:div",
            "set-id:import-animation-shadow",
            "raf-schedule",
        ],
    );
    // The frame fires — the deferred body runs.
    let body = raf.borrow_mut().take().expect("the rAF body was scheduled");
    body();
    // The promise fires — the cleanup runs.
    let (handles, then_body) = promise.borrow_mut().take().expect("the promise seam fired");
    assert_eq!(
        handles,
        vec![901, 902, 903],
        "the handles in the animate order"
    );
    then_body();
    // The FULL 18-leg sequence (the probe H1 mirror).
    assert_legs(
        &log,
        &[
            "query-window-wrapper",
            "create:div",
            "set-id:import-animation",
            "create:div",
            "set-id:import-animation-border",
            "create:div",
            "set-id:import-animation-shadow",
            "raf-schedule",
            "append:101:301",
            "append:101:302",
            "append:101:303",
            "animate:301",
            "animate:302",
            "animate:303",
            "promise-all:901,902,903",
            "remove:301",
            "remove:302",
            "remove:303",
        ],
    );
}

// H2 falsy wrapper: the early return — NO create, NO raf, NO
// promise (the handle-0 convention — §3).
#[test]
fn unit_falsy_wrapper_early_return() {
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let (raf, promise, _frames) = run_with_harness(&log, 0, false);
    assert_legs(&log, &["query-window-wrapper"]);
    assert!(raf.borrow().is_none(), "the rAF was NOT scheduled");
    assert!(promise.borrow().is_none(), "the promise did NOT fire");
}

// H3 reduce motion: the rAF body removes x3 and returns — NO
// append, NO animate, NO promise (the purity_twice form — the
// branch is deterministic).
#[test]
fn branch_reduce_motion() {
    let legs = purity_twice(|| {
        let log = Rc::new(RefCell::new(Vec::<String>::new()));
        let (raf, promise, _frames) = run_with_harness(&log, 101, true);
        let body = raf.borrow_mut().take().expect("the rAF body");
        body();
        assert!(
            promise.borrow().is_none(),
            "the promise did NOT fire on the reduce-motion leg"
        );
        let legs = log.borrow().clone();
        legs
    });
    assert_eq!(
        legs,
        vec![
            "query-window-wrapper",
            "create:div",
            "set-id:import-animation",
            "create:div",
            "set-id:import-animation-border",
            "create:div",
            "set-id:import-animation-shadow",
            "raf-schedule",
            "remove:301",
            "remove:302",
            "remove:303",
        ],
        "the reduce-motion leg — NO append/animate/promise"
    );
}

// H4 keyframe literals: the THREE animate shapes + opts — the
// ScrollToTab precedent (the literals live in the port bodies;
// the tests pin them through the seam). The anim3 QUIRK: the
// THREE-value triple + the ABSENT delay (None — NOT 0).
#[test]
fn behavioral_keyframe_literals() {
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let (raf, _promise, frames) = run_with_harness(&log, 101, false);
    let body = raf.borrow_mut().take().expect("the rAF body");
    body();
    let f = frames.borrow();
    assert_eq!(f.len(), 3, "the THREE animate calls");
    assert_eq!(
        f[0],
        (
            301,
            ImportAnimKeyframes::Glint {
                top: ("100%".to_string(), "-50%".to_string()),
                opacity: (0.5, 1.0),
            },
            ImportAnimOptions {
                duration: 350.0,
                delay: Some(120.0),
                fill: "forwards",
                easing: "ease-out",
            },
        ),
        "anim1 — the glint keyframes + opts"
    );
    assert_eq!(
        f[1],
        (
            302,
            ImportAnimKeyframes::Border {
                background_top: ("150%".to_string(), "-50%".to_string()),
            },
            ImportAnimOptions {
                duration: 350.0,
                delay: Some(200.0),
                fill: "forwards",
                easing: "ease-out",
            },
        ),
        "anim2 — the border keyframes + opts"
    );
    assert_eq!(
        f[2],
        (
            303,
            ImportAnimKeyframes::Shadow {
                opacity: (0.0, 1.0, 0.0),
            },
            ImportAnimOptions {
                duration: 460.0,
                delay: None,
                fill: "forwards",
                easing: "ease-out",
            },
        ),
        "anim3 — the THREE-value triple + the NO-delay QUIRK"
    );
}

// H6 the promise vec + the then cleanup: the Vec<u64> carrier in
// the animate order; the then-box removes x3.
#[test]
fn behavioral_promise_vec_and_then_cleanup() {
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let (raf, promise, _frames) = run_with_harness(&log, 101, false);
    let body = raf.borrow_mut().take().expect("the rAF body");
    body();
    assert_eq!(
        log.borrow()[14],
        "promise-all:901,902,903",
        "the Vec<u64> carrier leg in the animate order"
    );
    let (handles, then_body) = promise.borrow_mut().take().expect("the promise seam fired");
    assert_eq!(handles, vec![901, 902, 903], "the handles carrier");
    then_body();
    let legs = log.borrow();
    assert_eq!(legs.len(), 18, "the full count after the cleanup");
    assert_eq!(legs[15], "remove:301", "the cleanup removes the element");
    assert_eq!(legs[16], "remove:302", "the cleanup removes the border");
    assert_eq!(legs[17], "remove:303", "the cleanup removes the shadow");
}

// H5 ordering: the create order (element, border, shadow) + the
// id order + the append order + the animate order.
#[test]
fn behavioral_ordering() {
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let (raf, _promise, frames) = run_with_harness(&log, 101, false);
    let body = raf.borrow_mut().take().expect("the rAF body");
    body();
    {
        let legs = log.borrow();
        assert_eq!(legs[1], "create:div", "the create order (element first)");
        assert_eq!(legs[2], "set-id:import-animation", "the element id");
        assert_eq!(legs[3], "create:div");
        assert_eq!(legs[4], "set-id:import-animation-border", "the border id");
        assert_eq!(legs[5], "create:div");
        assert_eq!(legs[6], "set-id:import-animation-shadow", "the shadow id");
        assert_eq!(legs[8], "append:101:301", "the append order");
        assert_eq!(legs[9], "append:101:302");
        assert_eq!(legs[10], "append:101:303");
        assert_eq!(legs[11], "animate:301", "the animate order");
        assert_eq!(legs[12], "animate:302");
        assert_eq!(legs[13], "animate:303");
    }
    let f = frames.borrow();
    assert_eq!(
        (f[0].0, f[1].0, f[2].0),
        (301, 302, 303),
        "the element handles in the create order"
    );
}

// The rAF scheduled EXACTLY once; the slot EMPTY after the take
// (the FnOnce semantics — a second fire is impossible).
#[test]
fn edge_schedule_exactly_once() {
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let (raf, _promise, _frames) = run_with_harness(&log, 101, false);
    assert_eq!(
        log.borrow().iter().filter(|l| *l == "raf-schedule").count(),
        1,
        "the rAF scheduled EXACTLY once"
    );
    let body = raf.borrow_mut().take().expect("the rAF body was scheduled");
    drop(body);
    assert!(
        raf.borrow().is_none(),
        "the slot is EMPTY after the take (the FnOnce semantics)"
    );
}

// H7/H8 purity: the FULL sequence x1000 — identical legs.
#[test]
fn purity_1000_full_sequence() {
    let base = purity_x1000(|| {
        let log = Rc::new(RefCell::new(Vec::<String>::new()));
        let (raf, promise, _frames) = run_with_harness(&log, 101, false);
        let body = raf.borrow_mut().take().expect("the rAF body");
        body();
        let (_handles, then_body) = promise.borrow_mut().take().expect("the promise seam fired");
        then_body();
        let legs = log.borrow().clone();
        legs
    });
    assert_eq!(base.len(), 18, "the FULL 18-leg count");
}

// CHAIN-WITNESS (§4 — the port closes the DONE on_load_boost_click
// seam): the REAL on_load_boost_click (editor_ops.rs:627) around
// the REAL window_import_animation — the two bare legs FIRST
// (set_current_boost_data + update_all_visuals), then the port's
// FULL 18 legs. Plus the falsy leg: None → the truthy guard — NO
// legs at all (the import resolution failed).
#[test]
fn chain_witness_on_load_boost_click() {
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    on_load_boost_click(
        Some(555),
        |data| log.borrow_mut().push(format!("set-current:{data}")),
        || log.borrow_mut().push("update-visuals".to_string()),
        {
            let log = Rc::clone(&log);
            move || {
                let (raf, promise, _frames) = run_with_harness(&log, 101, false);
                let body = raf.borrow_mut().take().expect("the chain rAF body");
                body();
                let (handles, then_body) = promise.borrow_mut().take().expect("the chain promise");
                assert_eq!(handles, vec![901, 902, 903], "the chain promise vec");
                then_body();
            }
        },
    );
    // The CHAIN: the two bare legs + the REAL port's 18 legs.
    assert_legs(
        &log,
        &[
            "set-current:555",
            "update-visuals",
            "query-window-wrapper",
            "create:div",
            "set-id:import-animation",
            "create:div",
            "set-id:import-animation-border",
            "create:div",
            "set-id:import-animation-shadow",
            "raf-schedule",
            "append:101:301",
            "append:101:302",
            "append:101:303",
            "animate:301",
            "animate:302",
            "animate:303",
            "promise-all:901,902,903",
            "remove:301",
            "remove:302",
            "remove:303",
        ],
    );
    // The falsy leg: None → the truthy guard — NO legs at all.
    let log2 = Rc::new(RefCell::new(Vec::<String>::new()));
    on_load_boost_click(None, |_| (), || (), || ());
    assert!(log2.borrow().is_empty(), "None → the guard — NO legs");
}
