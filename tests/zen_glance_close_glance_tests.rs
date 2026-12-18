// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `close_glance` —
// `src/zen/glance/ZenGlanceManager.mjs:1071` (Q1253 — size 39):
// the glance closer — ALL SIX callees DONE. Pins from probe
// b289_probe.js H1-H9 (21/21; Node v24 host-language reimplementation
// with the # private methods as plain mock properties — the marker
// transcription-only). The currentParentTab?.linkedBrowser?.closest
// optional chain is HOST-RESOLVED (the container parameter — the
// probe pins the JS chain semantics; the Rust test pins the Option
// passthrough). The CHAIN-WITNESS test wires the REAL
// handle_confirmation_timeout (Q1256 DONE) into the seam — the
// onTabClose + hasFocused + buttons-present path fires the inner
// legs (query «.zen-glance-sidebar-close» + setAttribute
// «waitconfirmation» + setTimeout 3000) and the inner port RETURNS
// TRUE — the closer's THIRD guard fires (the removeAttribute leg
// NEVER runs).
use std::cell::RefCell;

use rewritten_rust::zen::glance::{close_glance, handle_confirmation_timeout};

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног +
// чистоты (синхронные швы — обычный RefCell, new_leg_log).
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, new_leg_log, purity_x1000};

// The scenario — the host-side state (the options + the guard
// results + the handles).
#[derive(Debug)]
struct CloseScen {
    no_animation: bool,
    on_tab_close: bool,
    set_new_id: Option<&'static str>,
    has_focused: bool,
    skip_permit_unload: bool,
    can_close: bool,
    permit_unload: bool,
    timeout_handled: bool,
    /// The HOST-RESOLVED optional-chain result (the
    /// currentParentTab?.linkedBrowser?.closest) — Some(55) = the
    /// chain intact; None = a chain break.
    container: Option<u64>,
    /// The querySelector result (the .zen-glance-sidebar-container).
    sidebar_buttons: Option<u64>,
    /// The animateGlanceClosing seam result (the promise handle —
    /// None = the JS undefined of the early animator paths).
    animate_result: Option<u64>,
}

impl CloseScen {
    /// H1 — the happy animated path.
    fn happy() -> Self {
        CloseScen {
            no_animation: false,
            on_tab_close: false,
            set_new_id: None,
            has_focused: false,
            skip_permit_unload: false,
            can_close: true,
            permit_unload: true,
            timeout_handled: false,
            container: Some(55),
            sidebar_buttons: Some(88),
            animate_result: Some(77),
        }
    }
}

/// The leg formatting: the Option handle — the number or «null».
fn fmt_opt(v: Option<u64>) -> String {
    match v {
        Some(handle) => handle.to_string(),
        None => "null".to_string(),
    }
}

/// The run — the logging harness (browser_wrapper = 101).
fn run_close(log: &RefCell<Vec<String>>, sc: &CloseScen) -> Option<u64> {
    close_glance(
        sc.no_animation,
        sc.on_tab_close,
        sc.set_new_id,
        sc.has_focused,
        sc.skip_permit_unload,
        101,
        sc.container,
        |on_tab_close| {
            log.borrow_mut().push(format!("can-close:{}", on_tab_close));
            sc.can_close
        },
        || {
            log.borrow_mut().push("check-permit".to_string());
            sc.permit_unload
        },
        |_wrapper, sel| {
            log.borrow_mut().push(format!("query:{}", sel));
            sc.sidebar_buttons
        },
        |on_tab_close, has_focused, buttons| {
            log.borrow_mut().push(format!(
                "handle-timeout:{},{},{}",
                on_tab_close,
                has_focused,
                fmt_opt(buttons)
            ));
            sc.timeout_handled
        },
        |_wrapper, name| {
            log.borrow_mut().push(format!("remove-attr:{}", name));
        },
        |container| {
            log.borrow_mut()
                .push(format!("clear-styles:{}", fmt_opt(container)));
        },
        |close_current_tab| {
            log.borrow_mut()
                .push(format!("quick-close:{}", close_current_tab));
        },
        |_wrapper, name, value| {
            log.borrow_mut()
                .push(format!("set-attr:{}={}", name, value));
        },
        |on_tab_close, container, buttons, new_id| {
            log.borrow_mut().push(format!(
                "animate-closing:{},{},{},{}",
                on_tab_close,
                fmt_opt(container),
                fmt_opt(buttons),
                new_id.unwrap_or("null")
            ));
            sc.animate_result
        },
    )
}

// H1 — the FULL happy animated sequence: 7 legs + the Some return
// (the animate seam result propagates).
#[test]
fn unit_happy_animated_legs() {
    let log = new_leg_log();
    let sc = CloseScen::happy();
    let ret = run_close(&log, &sc);
    assert_legs(
        &log,
        &[
            "can-close:false",
            "check-permit",
            "query:.zen-glance-sidebar-container",
            "handle-timeout:false,false,88",
            "remove-attr:has-finished-animation",
            "set-attr:animate=true",
            "animate-closing:false,55,88,null",
        ],
    );
    assert_eq!(ret, Some(77), "the animate result propagates");
}

// H2 — canCloseGlance false -> the FIRST guard: 1 leg + None.
#[test]
fn behavioral_guard_one() {
    let log = new_leg_log();
    let mut sc = CloseScen::happy();
    sc.can_close = false;
    let ret = run_close(&log, &sc);
    assert_legs(&log, &["can-close:false"]);
    assert_eq!(ret, None);
}

// H3 — the permit-unload guard: the false result -> 2 legs + None;
// skipPermitUnload true -> the check leg NEVER fires (the &&
// SHORT-CIRCUIT — probe H3b) and the animated path completes.
#[test]
fn behavioral_guard_two_permit() {
    let log = new_leg_log();
    let mut sc = CloseScen::happy();
    sc.permit_unload = false;
    let ret = run_close(&log, &sc);
    assert_legs(&log, &["can-close:false", "check-permit"]);
    assert_eq!(ret, None);

    let log = new_leg_log();
    let mut sc = CloseScen::happy();
    sc.permit_unload = false;
    sc.skip_permit_unload = true;
    let ret = run_close(&log, &sc);
    assert_legs(
        &log,
        &[
            "can-close:false",
            "query:.zen-glance-sidebar-container",
            "handle-timeout:false,false,88",
            "remove-attr:has-finished-animation",
            "set-attr:animate=true",
            "animate-closing:false,55,88,null",
        ],
    );
    assert_eq!(ret, Some(77));
}

// H4 — handleConfirmationTimeout true -> the THIRD guard: the legs
// STOP before the removeAttribute (probe H4).
#[test]
fn behavioral_guard_three_timeout() {
    let log = new_leg_log();
    let mut sc = CloseScen::happy();
    sc.on_tab_close = true;
    sc.has_focused = true;
    sc.timeout_handled = true;
    let ret = run_close(&log, &sc);
    assert_legs(
        &log,
        &[
            "can-close:true",
            "check-permit",
            "query:.zen-glance-sidebar-container",
            "handle-timeout:true,true,88",
        ],
    );
    assert_eq!(ret, None);
}

// H5 — the noAnimation branch: clear-styles(container) +
// quick-close:false + None (the animate seam NEVER fires).
#[test]
fn behavioral_no_animation_branch() {
    let log = new_leg_log();
    let mut sc = CloseScen::happy();
    sc.no_animation = true;
    let ret = run_close(&log, &sc);
    assert_legs(
        &log,
        &[
            "can-close:false",
            "check-permit",
            "query:.zen-glance-sidebar-container",
            "handle-timeout:false,false,88",
            "remove-attr:has-finished-animation",
            "clear-styles:55",
            "quick-close:false",
        ],
    );
    assert_eq!(ret, None);
}

// H6 — the container None passthrough (the JS chain break): the
// clear-styles seam receives None VERBATIM (the null-container
// TypeError policy is host-side — the port-doc quirk); the
// animated path forwards None into the animate seam.
#[test]
fn edge_container_none_passthrough() {
    let log = new_leg_log();
    let mut sc = CloseScen::happy();
    sc.no_animation = true;
    sc.container = None;
    run_close(&log, &sc);
    assert_eq!(log.borrow()[5], "clear-styles:null");

    let log = new_leg_log();
    let mut sc = CloseScen::happy();
    sc.container = None;
    run_close(&log, &sc);
    assert_eq!(log.borrow()[6], "animate-closing:false,null,88,null");
}

// H7 — the setNewID rider: the Option<&str> flows into the animate
// seam VERBATIM (the manageTabClose call-shape precedent — the JS
// :1700 passes isDifferent ? oldGlanceID : null).
#[test]
fn behavioral_set_new_id_rider() {
    let log = new_leg_log();
    let mut sc = CloseScen::happy();
    sc.on_tab_close = true;
    sc.set_new_id = Some("new-id");
    run_close(&log, &sc);
    assert_eq!(log.borrow()[6], "animate-closing:true,55,88,new-id");

    let log = new_leg_log();
    let mut sc = CloseScen::happy();
    sc.on_tab_close = true;
    run_close(&log, &sc);
    assert_eq!(log.borrow()[6], "animate-closing:true,55,88,null");
}

// H8 — the return propagation BOTH ways: the animator Some(42) ->
// Some(42); the animator None (the JS undefined of the early
// animator paths) -> None.
#[test]
fn behavioral_ret_propagation() {
    let log = new_leg_log();
    let mut sc = CloseScen::happy();
    sc.animate_result = Some(42);
    assert_eq!(run_close(&log, &sc), Some(42));

    let log = new_leg_log();
    let mut sc = CloseScen::happy();
    sc.animate_result = None;
    assert_eq!(run_close(&log, &sc), None);
}

// H9 — the PURITY: the SAME scenario x1000 — the return AND the
// leg sequence both identical.
#[test]
fn purity_1000_full_sequence() {
    let sc = CloseScen::happy();
    let result = purity_x1000(|| {
        let log = new_leg_log();
        let ret = run_close(&log, &sc);
        (ret, log.into_inner())
    });
    assert_eq!(result.0, Some(77));
    assert_eq!(result.1.len(), 7, "the leg count is pure too");
}

// CHAIN-WITNESS — the REAL handle_confirmation_timeout (Q1256
// DONE) inside the handle_confirmation seam: the onTabClose +
// hasFocused + buttons-present path fires the INNER legs (the
// query «.zen-glance-sidebar-close» + the setAttribute
// «waitconfirmation» true + the setTimeout 3000) and the inner
// port RETURNS TRUE — the closer's THIRD guard fires (the
// removeAttribute leg NEVER runs; the return None). 6 legs.
#[test]
fn chain_witness_confirmation_timeout() {
    let log = new_leg_log();
    let sc = CloseScen {
        on_tab_close: true,
        has_focused: true,
        ..CloseScen::happy()
    };
    let buttons = sc.sidebar_buttons;
    let ret = close_glance(
        sc.no_animation,
        sc.on_tab_close,
        sc.set_new_id,
        sc.has_focused,
        sc.skip_permit_unload,
        101,
        sc.container,
        |on_tab_close| {
            log.borrow_mut().push(format!("can-close:{}", on_tab_close));
            sc.can_close
        },
        || {
            log.borrow_mut().push("check-permit".to_string());
            sc.permit_unload
        },
        |_wrapper, sel| {
            log.borrow_mut().push(format!("query:{}", sel));
            buttons
        },
        |on_tab_close, has_focused, sidebar_buttons| {
            // The REAL handle_confirmation_timeout port inside the
            // seam (the confirmationTimeout member-read = false —
            // no existing timeout; the 3 sub-seams log).
            handle_confirmation_timeout(
                on_tab_close,
                has_focused,
                false,
                sidebar_buttons,
                |_el, sel| {
                    log.borrow_mut().push(format!("q-cancel:{}", sel));
                    99
                },
                |_el, name, value| {
                    log.borrow_mut()
                        .push(format!("set-attr-wait:{}={}", name, value));
                },
                |ms| {
                    log.borrow_mut().push(format!("set-timeout:{}", ms));
                },
            )
        },
        |_wrapper, name| {
            log.borrow_mut().push(format!("remove-attr:{}", name));
        },
        |container| {
            log.borrow_mut()
                .push(format!("clear-styles:{}", fmt_opt(container)));
        },
        |close_current_tab| {
            log.borrow_mut()
                .push(format!("quick-close:{}", close_current_tab));
        },
        |_wrapper, name, value| {
            log.borrow_mut()
                .push(format!("set-attr:{}={}", name, value));
        },
        |on_tab_close, container, btns, new_id| {
            log.borrow_mut().push(format!(
                "animate-closing:{},{},{},{}",
                on_tab_close,
                fmt_opt(container),
                fmt_opt(btns),
                new_id.unwrap_or("null")
            ));
            sc.animate_result
        },
    );
    assert_legs(
        &log,
        &[
            "can-close:true",
            "check-permit",
            "query:.zen-glance-sidebar-container",
            "q-cancel:.zen-glance-sidebar-close",
            "set-attr-wait:waitconfirmation=true",
            "set-timeout:3000",
        ],
    );
    assert_eq!(ret, None, "guard 3 fires — the inner port returned true");
}
