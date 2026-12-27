// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B257 (2026-12-27): backs queue Q0767 zenInitBrowserLayout --
// original src/zen/common/modules/ZenStartup.mjs:43 (method body
// :43-92). Ground truth: probe b257_probe.js 7/7 (this file backs
// pins P1.1-P1.7). Size 50 > 20 -- BUT the body has NO switch/match
// (the guard-if + the navbar for-loop + the delayed-branch if): the
// GOAL section 3 per-branch rule names switch/match branches ONLY,
// so the floor-7 set stands alone. The pins fold 1:1 (the happy-path
// full sequence, the guard skip, the loop absence console_error +
// continue, the never-settling lazy registration, the delayed-branch
// FALSE observer registration + unload listener, the both-absent
// loop convergence, the per-call idempotence).
// TIMING note: the :74 then-continuation runs AFTER the synchronous
// :81 branch (the JS microtask class) -- the pin fires the stored
// box explicitly (the mock class: registered, never auto-fired --
// the B256 timeout-slot pattern extended to the then box + the
// unload listener box).
// State: Rc<RefCell> witness -- the 'static boundary EXISTS here for
// the TWO boxed bodies (the workspaces_init_then continuation:
// ui_manager_init + check_for_welcome_page; the unload listener
// continuation: stop_observing_delayed_startup): those closures clone
// the Rc (the B246 t4 'static-side class); the remaining seams clone
// too (uniformity -- the B256 pattern). The hasInitializedLayout
// (:16) and observingDelayedStartup (:17) field writes are CARRIER
// writes (&mut bool -- the B253 DIRECT shape: top-level consumption,
// NO boxed capture of the carriers) -- asserted as VALUES, never
// events. run_port -- the TENTH confirmation (E0700 has not
// recurred since B246 t4).
#![forbid(unsafe_code)]
use rewritten_rust::zen::common::zen_init_browser_layout;
use std::cell::RefCell;
use std::rc::Rc;

struct Witness {
    events: Vec<String>,
}

fn witness() -> Rc<RefCell<Witness>> {
    Rc::new(RefCell::new(Witness { events: Vec::new() }))
}

/// Runs the port once against a shared witness; the seams are BUILT
/// HERE and consumed by the call (the B248-B256 run_port pattern).
/// Every seam closure clones the Rc (the 'static boundary -- the two
/// boxed bodies capture their continuations). The then box and the
/// unload listener box are STORED (registered, never auto-fired --
/// the mock class); the pins fire them explicitly where needed.
#[allow(clippy::too_many_arguments)]
fn run_port(
    w: &Rc<RefCell<Witness>>,
    has_layout: &mut bool,
    observing: &mut bool,
    nav_bar: bool,
    personal_toolbar: bool,
    delayed_flag: bool,
    then_slot: &Rc<RefCell<Option<Box<dyn FnOnce() + 'static>>>>,
    listener_slot: &Rc<RefCell<Option<Box<dyn FnOnce() + 'static>>>>,
) {
    let w_get_el = Rc::clone(w);
    let w_find = Rc::clone(w);
    let w_ce = Rc::clone(w);
    let w_ac = Rc::clone(w);
    let w_dt = Rc::clone(w);
    let w_pre = Rc::clone(w);
    let w_then = Rc::clone(w);
    let w_then_slot = Rc::clone(then_slot);
    let w_ui = Rc::clone(w);
    let w_cfp = Rc::clone(w);
    let w_dsf = Rc::clone(w);
    let w_ao = Rc::clone(w);
    let w_ael = Rc::clone(w);
    let w_so = Rc::clone(w);
    let w_slot = Rc::clone(listener_slot);
    zen_init_browser_layout(
        has_layout,
        move |id| {
            // The TOTAL lookup seam (the welcome_ops/B256 precedent
            // class): the bare-chain null legs are OUT OF SCOPE --
            // the seam is total by contract (the Q2655 doctrine).
            w_get_el.borrow_mut().events.push(format!("get_el:{id}"));
            1 // the opaque u64 handle
        },
        move |id| {
            // The absence-carrying lookup seam -- the :53 loop lookups
            // (the source EXPLICITLY checks :54). The witness record
            // is UNIFIED with the total seam (get_el:<id>) -- the
            // probe mirrors the same vocabulary (the seam split is a
            // Rust-side design artifact, invisible in the stream).
            w_find.borrow_mut().events.push(format!("get_el:{id}"));
            if id == "nav-bar" {
                nav_bar.then_some(1)
            } else {
                personal_toolbar.then_some(1)
            }
        },
        move |msg| {
            w_ce.borrow_mut()
                .events
                .push(format!("console_error:{msg}"));
        },
        move |_container, _node| {
            // The handles are opaque -- the witness carries the call
            // only (the element identity rides get_el/find records).
            w_ac.borrow_mut().events.push("append_child".to_string());
        },
        move |first, second| {
            // The FUSED fallback seam (the B256 places_rebuilt_then
            // class): the port carries BOTH VERBATIM ids; the ||
            // chain is host-resolved (the both-absent null leg
            // throws host-side -- QUIRK, recorded).
            w_dt.borrow_mut()
                .events
                .push(format!("deck_template:{first}:{second}"));
            1
        },
        move |_browser, _child| {
            w_pre.borrow_mut().events.push("prepend".to_string());
        },
        move |b| {
            w_then
                .borrow_mut()
                .events
                .push("then_registered".to_string());
            *w_then_slot.borrow_mut() = Some(b);
        },
        move || {
            w_ui.borrow_mut().events.push("ui_manager_init".to_string());
        },
        move || {
            w_cfp
                .borrow_mut()
                .events
                .push("check_for_welcome_page".to_string());
        },
        delayed_flag,
        move || {
            w_dsf
                .borrow_mut()
                .events
                .push("delayed_startup_finished".to_string());
        },
        move |topic| {
            w_ao.borrow_mut()
                .events
                .push(format!("add_observer:{topic}"));
        },
        observing,
        move |evt, b, once| {
            w_ael
                .borrow_mut()
                .events
                .push(format!("listener:{evt}:{once}"));
            *w_slot.borrow_mut() = Some(b);
        },
        move || {
            w_so.borrow_mut().events.push("stop_observing".to_string());
        },
    );
}

/// The P1.1 happy-path sequence: BOTH navbar nodes present, the then
/// body settles AFTER the synchronous :81 branch (the microtask
/// timing -- the pin fires the slot explicitly), the flag TRUE takes
/// the direct delayed_startup_finished call (:82).
const P1_EXPECTED: [&str; 15] = [
    "get_el:zen-appcontent-navbar-container",
    "get_el:nav-bar",
    "append_child",
    "get_el:PersonalToolbar",
    "append_child",
    "deck_template:tab-notification-deck-template:tab-notification-deck",
    "get_el:browser",
    "prepend",
    "get_el:browser",
    "get_el:notifications-toolbar",
    "prepend",
    "then_registered",
    "delayed_startup_finished",
    "ui_manager_init",
    "check_for_welcome_page",
];

fn slot() -> Rc<RefCell<Option<Box<dyn FnOnce() + 'static>>>> {
    Rc::new(RefCell::new(None))
}

#[test]
fn t1_happy_path_full_sequence() {
    // P1.1: the guard passes (:44 FALSE) + the carrier writes TRUE
    // (:47); the full body sequence -- the loop appends BOTH nodes,
    // the fused deck fallback carries BOTH VERBATIM ids in order,
    // the TWO browser prepends, the then registration; the :81 flag
    // TRUE takes the DIRECT delayed_startup_finished call (:82) BEFORE
    // the then body settles; the carriers: layout TRUE, observing
    // stays FALSE (the TRUE branch NEVER writes :85).
    let w = witness();
    let s = slot();
    let l = slot();
    let mut layout = false;
    let mut observing = false;
    run_port(&w, &mut layout, &mut observing, true, true, true, &s, &l);
    if let Some(b) = s.borrow_mut().take() {
        b();
    }
    let log = w.borrow();
    assert_eq!(log.events, P1_EXPECTED);
    assert!(layout);
    assert!(!observing);
}

#[test]
fn t2_guard_skip_early_return() {
    // P1.2: the carrier is TRUE at entry -- the :44-46 guard RETURNS
    // IMMEDIATELY: ZERO events; the :47 write never happens (the
    // carrier STAYS true -- VALUE-asserted, the B253 carrier class).
    let w = witness();
    let s = slot();
    let l = slot();
    let mut layout = true;
    let mut observing = false;
    run_port(&w, &mut layout, &mut observing, true, true, true, &s, &l);
    let log = w.borrow();
    assert!(log.events.is_empty());
    assert!(layout);
    assert!(!observing);
}

#[test]
fn t3_loop_absence_console_error_and_continue() {
    // P1.3: nav-bar ABSENT -- the :54 check fires: the VERBATIM
    // console_error message "Could not find node with id: " + id
    // (:55) and CONTINUE -- PersonalToolbar still appends (the loop
    // completes; ONE append_child only).
    let w = witness();
    let s = slot();
    let l = slot();
    let mut layout = false;
    let mut observing = false;
    run_port(&w, &mut layout, &mut observing, false, true, true, &s, &l);
    if let Some(b) = s.borrow_mut().take() {
        b();
    }
    let log = w.borrow();
    assert_eq!(
        &log.events[..5],
        [
            "get_el:zen-appcontent-navbar-container",
            "get_el:nav-bar",
            "console_error:Could not find node with id: nav-bar",
            "get_el:PersonalToolbar",
            "append_child",
        ]
    );
    assert_eq!(
        log.events.iter().filter(|e| *e == "append_child").count(),
        1
    );
    assert!(log
        .events
        .iter()
        .any(|e| e == "console_error:Could not find node with id: nav-bar"));
}

#[test]
fn t4_never_settling_lazy_registration() {
    // P1.4: the :74 then NEVER settles -- the registration is the ONLY
    // then-event; the body NEVER runs (ui_manager_init +
    // check_for_welcome_page absent -- the B150 lazy class); the :81
    // branch STILL fires (it sits OUTSIDE the try block) --
    // delayed_startup_finished present; the layout carrier TRUE.
    let w = witness();
    let s = slot();
    let l = slot();
    let mut layout = false;
    let mut observing = false;
    run_port(&w, &mut layout, &mut observing, true, true, true, &s, &l);
    // NO settle -- the then box stays stored.
    let log = w.borrow();
    assert_eq!(log.events.len(), 13);
    assert_eq!(log.events[11], "then_registered");
    assert_eq!(log.events[12], "delayed_startup_finished");
    assert!(!log
        .events
        .iter()
        .any(|e| e == "ui_manager_init" || e == "check_for_welcome_page"));
    assert!(layout);
}

#[test]
fn t5_delayed_branch_false_observer_registration() {
    // P1.5: the :81 flag FALSE -- the ELSE branch: the VERBATIM topic
    // add_observer("browser-delayed-startup-finished") (:84), the
    // observing carrier writes TRUE (:85 -- VALUE), the unload
    // listener registers with the VERBATIM event "unload" + the
    // VERBATIM once-true option (:86-90); the DIRECT delayed call is
    // ABSENT. Firing the stored listener box runs the guard seam
    // (:88 -- stop_observing).
    let w = witness();
    let s = slot();
    let l = slot();
    let mut layout = false;
    let mut observing = false;
    run_port(&w, &mut layout, &mut observing, true, true, false, &s, &l);
    let log = w.borrow();
    assert_eq!(log.events.len(), 14);
    assert_eq!(
        log.events[12],
        "add_observer:browser-delayed-startup-finished"
    );
    assert_eq!(log.events[13], "listener:unload:true");
    assert!(!log.events.iter().any(|e| e == "delayed_startup_finished"));
    assert!(observing);
    drop(log);
    if let Some(b) = l.borrow_mut().take() {
        b();
    }
    let log = w.borrow();
    assert_eq!(log.events[14], "stop_observing");
}

#[test]
fn t6_both_absent_loop_convergence() {
    // P1.6: BOTH navbar nodes ABSENT -- TWO VERBATIM console_error
    // messages (the loop CONTINUE path NEVER throws -- the try block
    // COMPLETES: the deck fallback, the prepends and the then
    // registration all run); ZERO append_child.
    let w = witness();
    let s = slot();
    let l = slot();
    let mut layout = false;
    let mut observing = false;
    run_port(&w, &mut layout, &mut observing, false, false, true, &s, &l);
    if let Some(b) = s.borrow_mut().take() {
        b();
    }
    let log = w.borrow();
    assert_eq!(
        &log.events[..5],
        [
            "get_el:zen-appcontent-navbar-container",
            "get_el:nav-bar",
            "console_error:Could not find node with id: nav-bar",
            "get_el:PersonalToolbar",
            "console_error:Could not find node with id: PersonalToolbar",
        ]
    );
    assert!(!log.events.iter().any(|e| *e == "append_child"));
    assert!(log.events.iter().any(|e| e == "then_registered"));
    assert!(log
        .events
        .iter()
        .any(|e| e == "deck_template:tab-notification-deck-template:tab-notification-deck"));
}

#[test]
fn t7_per_call_idempotence_guard() {
    // P1.7: per-call semantics: TWO calls -- the FIRST runs the full
    // body (the carrier writes TRUE at :47); the SECOND hits the
    // :44 guard (the carrier is TRUE) and RETURNS IMMEDIATELY -- the
    // events are UNCHANGED (the idempotence class); the carrier
    // stays TRUE (the second write is unobservable -- the B253
    // carrier class).
    let w = witness();
    let s = slot();
    let l = slot();
    let mut layout = false;
    let mut observing = false;
    run_port(&w, &mut layout, &mut observing, true, true, true, &s, &l);
    run_port(&w, &mut layout, &mut observing, true, true, true, &s, &l);
    if let Some(b) = s.borrow_mut().take() {
        b();
    }
    let log = w.borrow();
    assert_eq!(log.events, P1_EXPECTED);
    assert!(layout);
}
