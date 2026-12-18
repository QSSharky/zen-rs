// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `on_name_text_click` —
// `src/zen/boosts/ZenBoostsEditor.mjs:1502` (Q0511 — size 33,
// SYNC, dom-flag): the context-menu popup wiring — the FOUR
// getElementById queries + the popupshown listener (the {once: true}
// flag) + the openPopup call (the sibling shape). Pins from probe
// b291_probe.js H1-H6 (8/8; Node v24 host-language reimplementation
// with the EXPLICIT fire point — the JS DOM fires popupshown async
// after openPopup returned; the tests control WHEN the Box'd
// callback fires to witness the LAZY member read — the
// CHAIN-WITNESS slot carries the lazy-read witness instead: NO
// DONE-callee delegation exists — all the callees are host-side
// DOM). Citation: ZenBoostsEditor.mjs:1502 — the queue row Q0511.
//
// The log is Rc<RefCell<Vec<String>>> (NOT new_leg_log): the 'static
// seams (read/set_attribute/remove_attribute) are captured inside
// the Box'd callback body (the B286 window_import_animation
// precedent — 'static-шейвы не могут заимствовать обычный RefCell).

use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::boosts::editor_ops::on_name_text_click;

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног +
// чистоты (Rc<RefCell> — см. шапку).
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, purity_x1000};

/// The registration — the logging harness (the handles: items
/// rename/delete/reset = 11/22/33 via the selector match; popup =
/// 44). The callback rides the store cell (the tests FIRE it).
fn run_click(
    log: &Rc<RefCell<Vec<String>>>,
    store: &Rc<RefCell<Option<Box<dyn FnOnce() + 'static>>>>,
    read_cell: &Rc<RefCell<bool>>,
    event_target: u64,
    event_handle: u64,
) {
    let log_q = Rc::clone(log);
    let log_r = Rc::clone(log);
    let log_s = Rc::clone(log);
    let log_rm = Rc::clone(log);
    let log_a = Rc::clone(log);
    let log_o = Rc::clone(log);
    let store_c = Rc::clone(store);
    let read_c = Rc::clone(read_cell);
    on_name_text_click(
        event_target,
        event_handle,
        move |sel| {
            log_q.borrow_mut().push(format!("get-element:{}", sel));
            match sel {
                "zen-boost-edit-rename" => 11,
                "zen-boost-edit-delete" => 22,
                "zen-boost-edit-reset" => 33,
                _ => 44,
            }
        },
        move || {
            log_r.borrow_mut().push("read".to_string());
            *read_c.borrow()
        },
        move |el, name, value| {
            log_s
                .borrow_mut()
                .push(format!("set-attr:{}:{}=[{}]", el, name, value));
        },
        move |el, name| {
            log_rm
                .borrow_mut()
                .push(format!("remove-attr:{}:{}", el, name));
        },
        move |popup, name, once, cb| {
            log_a
                .borrow_mut()
                .push(format!("add-listener:{}:{}:once={}", popup, name, once));
            *store_c.borrow_mut() = Some(cb);
        },
        move |anchor, placement, x, y, is_ctx, attr_override, event| {
            log_o.borrow_mut().push(format!(
                "open-popup:{}:{}:{}:{}:{}:{}:{}",
                anchor, placement, x, y, is_ctx, attr_override, event
            ));
        },
    );
}

/// The FIRE point — the Box'd callback taken and invoked (the
/// JS popupshown firing — the tests decide WHEN — the lazy
/// witness).
fn fire(store: &Rc<RefCell<Option<Box<dyn FnOnce() + 'static>>>>) {
    let cb = store
        .borrow_mut()
        .take()
        .expect("the popupshown callback was registered");
    cb();
}

// H1 — the FULL registration chain: 6 legs (the FOUR queries in
// the source ORDER + the listener with the once-flag + the
// openPopup with ALL the literals and handles).
#[test]
fn unit_registration_legs() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let store = Rc::new(RefCell::new(None));
    let cell = Rc::new(RefCell::new(false));
    run_click(&log, &store, &cell, 55, 66);
    assert_legs(
        log.as_ref(),
        &[
            "get-element:zen-boost-edit-rename",
            "get-element:zen-boost-edit-delete",
            "get-element:zen-boost-edit-reset",
            "get-element:zenBoostContextMenu",
            "add-listener:44:popupshown:once=true",
            "open-popup:55:bottomcenter topcenter:0:0:true:false:66",
        ],
    );
}

// H2 — the DISABLE fire: changeWasMade false -> shouldDisable true
// -> setAttribute «disabled» with the EMPTY-STRING value x3 in the
// items order (rename -> delete -> reset). The read seam rides its
// OWN «read» leg (the harness witness — the probe reads the member
// without a leg): 6 reg + 1 read + 3 fire = 10.
#[test]
fn behavioral_callback_disable() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let store = Rc::new(RefCell::new(None));
    let cell = Rc::new(RefCell::new(false));
    run_click(&log, &store, &cell, 55, 66);
    fire(&store);
    let legs = log.borrow();
    assert_eq!(legs.len(), 10, "6 reg + 1 read + 3 fire");
    assert_eq!(legs[6], "read");
    assert_eq!(legs[7], "set-attr:11:disabled=[]");
    assert_eq!(legs[8], "set-attr:22:disabled=[]");
    assert_eq!(legs[9], "set-attr:33:disabled=[]");
}

// H3 — the ENABLE fire: changeWasMade true -> removeAttribute x3
// (6 reg + 1 read + 3 fire = 10).
#[test]
fn behavioral_callback_enable() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let store = Rc::new(RefCell::new(None));
    let cell = Rc::new(RefCell::new(true));
    run_click(&log, &store, &cell, 55, 66);
    fire(&store);
    let legs = log.borrow();
    assert_eq!(legs.len(), 10);
    assert_eq!(legs[6], "read");
    assert_eq!(legs[7], "remove-attr:11:disabled");
    assert_eq!(legs[8], "remove-attr:22:disabled");
    assert_eq!(legs[9], "remove-attr:33:disabled");
}

// H4 — the LAZY read witness: NO read at registration; the value
// flips AFTER registration -> the fire sees the NEW value (the JS
// reads changeWasMade at popupshown time — the eager parameter
// would diverge — the class AVOIDED via the read seam).
#[test]
fn behavioral_lazy_read() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let store = Rc::new(RefCell::new(None));
    let cell = Rc::new(RefCell::new(false));
    run_click(&log, &store, &cell, 55, 66);
    assert!(
        !log.borrow().contains(&"read".to_string()),
        "no read at registration (lazy)"
    );
    *cell.borrow_mut() = true;
    fire(&store);
    let legs = log.borrow();
    assert_eq!(legs[6], "read");
    assert_eq!(legs[7], "remove-attr:11:disabled", "the NEW value");
    assert_eq!(
        legs.iter().filter(|l| *l == "read").count(),
        1,
        "the read fires EXACTLY once per callback"
    );
}

// H5 — the handle passthrough: the anchor/event handles flow into
// the openPopup leg VERBATIM.
#[test]
fn edge_handles_passthrough() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let store = Rc::new(RefCell::new(None));
    let cell = Rc::new(RefCell::new(false));
    run_click(&log, &store, &cell, 77, 88);
    assert_eq!(
        log.borrow()[5],
        "open-popup:77:bottomcenter topcenter:0:0:true:false:88"
    );
}

// H6 — the FOUR query IDs VERBATIM in the source order (the FULL
// registration chain — assert_legs compares the WHOLE log: 6 legs,
// the query IDs FIRST).
#[test]
fn behavioral_query_ids() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let store = Rc::new(RefCell::new(None));
    let cell = Rc::new(RefCell::new(false));
    run_click(&log, &store, &cell, 55, 66);
    assert_legs(
        log.as_ref(),
        &[
            "get-element:zen-boost-edit-rename",
            "get-element:zen-boost-edit-delete",
            "get-element:zen-boost-edit-reset",
            "get-element:zenBoostContextMenu",
            "add-listener:44:popupshown:once=true",
            "open-popup:55:bottomcenter topcenter:0:0:true:false:66",
        ],
    );
}

// H7 — the PURITY: register + fire x1000 — the leg sequence
// identical (6 reg + 1 read + 3 fire = 10).
#[test]
fn purity_1000_register_and_fire() {
    let legs = purity_x1000(|| {
        let log = Rc::new(RefCell::new(Vec::<String>::new()));
        let store = Rc::new(RefCell::new(None));
        let cell = Rc::new(RefCell::new(false));
        run_click(&log, &store, &cell, 55, 66);
        fire(&store);
        let legs = log.borrow().clone();
        legs
    });
    assert_eq!(legs.len(), 10);
    assert_eq!(
        legs[5],
        "open-popup:55:bottomcenter topcenter:0:0:true:false:66"
    );
    assert_eq!(legs[9], "set-attr:33:disabled=[]");
}
