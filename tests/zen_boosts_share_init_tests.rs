// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `init` — `src/zen/boosts/ZenBoostShare
// Dialog.mjs:71` (Q0423 — size 49, SYNC): the cancel-button wiring
// triple + the FIVE listener registrations (bodies HOST-WIRED) + the
// TWO input value writes + the display-name pref READ + the heart-img
// decode chain + the FOUR call legs IN ORDER (initIcon -> initSignature
// -> updatePaneButtonStyle -> rAF(initCapturedSite)) + the
// PrivateBrowsingUtils gate. NON-FLAT import (the zen-level flat `init`
// rides zen::mods::marketplace — the B290/B245/B155 chain). Pins from
// probe b402_probe.mjs H1-H11.
use rewritten_rust::zen::boosts::share_dialog_lifecycle::init;
use std::cell::RefCell;
use std::rc::Rc;

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног + чистоты.
#[path = "common/mod.rs"]
mod harness;
use harness::purity_x1000;

// The FIXED handles: doc=101, pane_left=102, pane_right=103,
// info_button=104, hide_screenshot=105, name=106, author_name=107,
// heart_img=108, opener_win=109; get_button yields cancel=110.
const DOC_EL: u64 = 101;
const PANE_LEFT_EL: u64 = 102;
const PANE_RIGHT_EL: u64 = 103;
const INFO_BUTTON_EL: u64 = 104;
const HIDE_SCREENSHOT_EL: u64 = 105;
const NAME_EL: u64 = 106;
const AUTHOR_NAME_EL: u64 = 107;
const HEART_IMG_EL: u64 = 108;
const OPENER_WIN_EL: u64 = 109;
const CANCEL_EL: u64 = 110;
const BOOST_NAME: &str = "MyBoost";
const PREF_VALUE: &str = "Ada Lovelace";

// The rAF callback slot (the reset_signature CallbackSlot precedent):
// the port hands the Box-closure over; the test fires it LATER.
type CallbackSlot = Rc<RefCell<Option<Box<dyn FnOnce()>>>>;

fn witness() -> (Rc<RefCell<Vec<String>>>, CallbackSlot) {
    (
        Rc::new(RefCell::new(Vec::<String>::new())),
        Rc::new(RefCell::new(None)),
    )
}

/// The run — every seam onto ONE shared Rc log (the 'static-bound
/// seams — the rAF callback + the captured-site closure — need the
/// Rc-clone pattern, NOT plain references).
fn run(log: &Rc<RefCell<Vec<String>>>, heart_img: Option<u64>, private: bool, slot: &CallbackSlot) {
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    let l3 = Rc::clone(log);
    let l4 = Rc::clone(log);
    let l5 = Rc::clone(log);
    let l6 = Rc::clone(log);
    let l7 = Rc::clone(log);
    let l8 = Rc::clone(log);
    let l9 = Rc::clone(log);
    let l10 = Rc::clone(log);
    let l11 = Rc::clone(log);
    let l12 = Rc::clone(log);
    let l13 = Rc::clone(log);
    let l14 = Rc::clone(log);
    let l15 = Rc::clone(log);
    let parked = Rc::clone(slot);
    init(
        BOOST_NAME,
        DOC_EL,
        PANE_LEFT_EL,
        PANE_RIGHT_EL,
        INFO_BUTTON_EL,
        HIDE_SCREENSHOT_EL,
        NAME_EL,
        AUTHOR_NAME_EL,
        heart_img,
        OPENER_WIN_EL,
        move |name: &str| {
            l1.borrow_mut().push(format!("get-button:{name}"));
            CANCEL_EL
        },
        move |el: u64, cls: &str| {
            l2.borrow_mut().push(format!("class-list-add:{el}:{cls}"));
        },
        move |el: u64, order: &str| {
            l3.borrow_mut().push(format!("style-order:{el}={order}"));
        },
        move |el: u64, prop: &str, value: &str, priority: &str| {
            l4.borrow_mut()
                .push(format!("style-prop:{el}:{prop}:{value}:{priority}"));
        },
        move |el: u64, event: &str| {
            l5.borrow_mut().push(format!("listener:{el}:{event}"));
        },
        move |el: u64, value: &str| {
            l6.borrow_mut().push(format!("set-value:{el}={value}"));
        },
        move |key: &str, default: &str| {
            l7.borrow_mut().push(format!("get-pref:{key}:{default}"));
            PREF_VALUE.to_string()
        },
        move |el: u64| {
            l8.borrow_mut().push(format!("decode-heart:{el}"));
        },
        move || {
            l9.borrow_mut().push("init-icon".to_string());
        },
        move || {
            l10.borrow_mut().push("init-signature".to_string());
        },
        move || {
            l11.borrow_mut()
                .push("update-pane-button-style".to_string());
        },
        move |cb: Box<dyn FnOnce() + 'static>| {
            l12.borrow_mut().push("raf-register".to_string());
            parked.borrow_mut().replace(cb);
        },
        move || {
            l13.borrow_mut().push("init-captured-site".to_string());
        },
        move |el: u64| {
            l14.borrow_mut().push(format!("is-private:{el}"));
            private
        },
        move |hidden: bool| {
            l15.borrow_mut()
                .push(format!("set-screenshot-hidden:{hidden}"));
        },
    );
}

#[test]
fn unit_cancel_wiring_triple_verbatim() {
    // H1: the cancel quad — getButton «cancel» + classList «ghost» +
    // style order «-1» + setProperty margin-inline-end/auto/important
    // (the B290 ReceiveDialog quad MINUS the l10n/preview legs). The
    // FULL chain is 17 legs (heart absent, non-private) — the prefix
    // is witnessed by index (assert_legs compares the WHOLE chain).
    let (log, slot) = witness();
    run(&log, None, false, &slot);
    let legs = log.borrow();
    assert_eq!(legs[0], "get-button:cancel");
    assert_eq!(legs[1], "class-list-add:110:ghost");
    assert_eq!(legs[2], "style-order:110=-1");
    assert_eq!(legs[3], "style-prop:110:margin-inline-end:auto:important");
}

#[test]
fn unit_five_listener_registrations_in_order() {
    // H2: the FIVE registrations IN ORDER — dialogaccept (doc) + click
    // (pane-left) + click (pane-right) + click (info-button) + command
    // (hide-screenshot). The bodies are HOST-WIRED (registration-only).
    let (log, slot) = witness();
    run(&log, None, false, &slot);
    let legs = log.borrow();
    assert_eq!(legs[4], "listener:101:dialogaccept");
    assert_eq!(legs[5], "listener:102:click");
    assert_eq!(legs[6], "listener:103:click");
    assert_eq!(legs[7], "listener:104:click");
    assert_eq!(legs[8], "listener:105:command");
}

#[test]
fn unit_name_and_author_value_writes() {
    // H3: the `.value` writes (NOT textContent) + the pref READ with
    // the VERBATIM key + the empty default PORT-SIDE.
    let (log, slot) = witness();
    run(&log, None, false, &slot);
    let legs = log.borrow();
    assert_eq!(legs[9], "set-value:106=MyBoost");
    assert_eq!(legs[10], "get-pref:zen.share.display-name:");
    assert_eq!(legs[11], "set-value:107=Ada Lovelace");
}

#[test]
fn unit_heart_decode_present() {
    // H4/H8: the heart element present -> the decode chain fires (the
    // optional decode + the noop catch are HOST-WIRED).
    let (log, slot) = witness();
    run(&log, Some(HEART_IMG_EL), false, &slot);
    assert!(log.borrow().contains(&"decode-heart:108".to_string()));
}

#[test]
fn unit_heart_absent_silent() {
    // H7: the nullish heart element -> the TRIPLE optional chain
    // SILENTLY skips the decode leg.
    let (log, slot) = witness();
    run(&log, None, false, &slot);
    assert!(!log.borrow().contains(&"decode-heart:108".to_string()));
}

#[test]
fn unit_same_batch_call_legs_in_order() {
    // H5: the FOUR call legs IN ORDER — init-icon -> init-signature ->
    // update-pane-button-style -> raf-register (the rAF callback is
    // PARKED, fired separately — H9).
    let (log, slot) = witness();
    run(&log, None, false, &slot);
    let legs = log.borrow();
    assert_eq!(legs[12], "init-icon");
    assert_eq!(legs[13], "init-signature");
    assert_eq!(legs[14], "update-pane-button-style");
    assert_eq!(legs[15], "raf-register");
}

#[test]
fn unit_raf_callback_fires_init_captured_site() {
    // H9: the parked rAF callback, when the host runs it, fires the
    // captured Q0426 seam (the Box-closure over the same-batch seam).
    let (log, slot) = witness();
    run(&log, None, false, &slot);
    assert!(!log.borrow().contains(&"init-captured-site".to_string()));
    let cb = slot.borrow_mut().take().expect("rAF callback parked");
    cb();
    assert!(log.borrow().contains(&"init-captured-site".to_string()));
}

#[test]
fn unit_private_window_sets_screenshot_hidden() {
    // H6/H11: the private window -> setScreenshotHidden(true) (the DONE
    // Q0432 delegate, HOST-WIRED).
    let (log, slot) = witness();
    run(&log, None, true, &slot);
    let legs = log.borrow();
    assert_eq!(legs[16], "is-private:109");
    assert_eq!(legs[17], "set-screenshot-hidden:true");
}

#[test]
fn unit_non_private_no_hidden_call() {
    // H6 sibling: the non-private window -> NO setScreenshotHidden call.
    let (log, slot) = witness();
    run(&log, None, false, &slot);
    assert!(!log
        .borrow()
        .contains(&"set-screenshot-hidden:true".to_string()));
    assert!(log.borrow().contains(&"is-private:109".to_string()));
}

#[test]
fn purity_1000_full_chain() {
    // The initializer's leg chain is stable across 1000 calls (heart
    // absent, non-private: 17 legs).
    let legs = purity_x1000(|| {
        let (log, slot) = witness();
        run(&log, None, false, &slot);
        let legs_out = log.borrow().clone();
        legs_out
    });
    assert_eq!(legs.len(), 17);
    assert_eq!(legs[0], "get-button:cancel");
    assert_eq!(legs[16], "is-private:109");
}
