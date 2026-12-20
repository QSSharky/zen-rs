// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `on_share_pressed` — `src/zen/boosts/
// ZenBoostShareDialog.mjs:302` (Q0433 — size 64, ASYNC): the isSharing
// guard + the sync disable/blur/showing legs + the boostName trim/
// fallback + the shared payload build (the FOUR conditional members) +
// the HOST-SIDE await findOrCreateShare + the SUCCESS chain (pref WRITE
// + clipboard + the remaining-pulse timeout chain) + the CATCH chain
// (removeAttribute + showCreateError + re-enable + isSharing false).
// The TWO-MOVE timeout necessity: set_timeout (port-side) +
// set_timeout_close (captured by the deferred closure) — both
// host-wired to this.win.setTimeout (the module doc). Pins from probe
// b402_probe.mjs P1-P13.
use rewritten_rust::zen::boosts::{on_share_pressed, ShareRequest};
use std::cell::RefCell;
use std::rc::Rc;

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног + чистоты.
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, new_leg_log, purity_x1000};

// The FIXED handles: name_input=401, author_input=402, animation=403,
// canvas=404, opener_win=405; get_button yields accept=406; the share
// handle yielded by the seam = 407.
const NAME_INPUT_EL: u64 = 401;
const AUTHOR_INPUT_EL: u64 = 402;
const ANIMATION_EL: u64 = 403;
const CANVAS_EL: u64 = 404;
const OPENER_WIN_EL: u64 = 405;
const ACCEPT_EL: u64 = 406;
const SHARE_HANDLE: u64 = 407;
const DOMAIN: &str = "example.com";
const FALLBACK_NAME: &str = "FallbackBoost";

// The two deferred-callback slots (the reset_signature CallbackSlot
// precedent): the outer pulse timeout + the inner close timeout.
type CallbackSlot = Rc<RefCell<Option<Box<dyn FnOnce()>>>>;

fn witness() -> (Rc<RefCell<Vec<String>>>, CallbackSlot, CallbackSlot) {
    (
        Rc::new(RefCell::new(Vec::<String>::new())),
        Rc::new(RefCell::new(None)),
        Rc::new(RefCell::new(None)),
    )
}

/// The captured findOrCreateShare arguments (the request + the name
/// option — asserted AFTER the call, not inside the seam).
type Captured = Rc<RefCell<Option<(ShareRequest, Option<String>)>>>;

/// The run — the isSharing-false path, the full success chain. The
/// find-share seam CAPTURES the request and delivers the RESOLVED
/// handle (the B205 precedent — the await is HOST-SIDE); the two
/// timeout seams log the delay and PARK the deferred callbacks.
fn run(
    log: &Rc<RefCell<Vec<String>>>,
    captured: &Captured,
    name_value: &str,
    author_value: &str,
    icon: Option<&str>,
    has_screenshot: bool,
    hide_screenshot: bool,
    elapsed_ms: f64,
    signature: Option<u64>,
    share_result: Result<u64, String>,
    slot_outer: &CallbackSlot,
    slot_inner: &CallbackSlot,
) {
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
    let cap = Rc::clone(captured);
    let parked_outer = Rc::clone(slot_outer);
    let parked_inner = Rc::clone(slot_inner);
    on_share_pressed(
        false,
        NAME_INPUT_EL,
        AUTHOR_INPUT_EL,
        ANIMATION_EL,
        CANVAS_EL,
        OPENER_WIN_EL,
        DOMAIN,
        FALLBACK_NAME,
        name_value,
        author_value,
        icon,
        has_screenshot,
        hide_screenshot,
        elapsed_ms,
        move |name: &str| {
            l1.borrow_mut().push(format!("get-button:{name}"));
            ACCEPT_EL
        },
        move |el: u64, disabled: bool| {
            l2.borrow_mut()
                .push(format!("button-disabled:{el}:{disabled}"));
        },
        move |el: u64| {
            l3.borrow_mut().push(format!("blur:{el}"));
        },
        move |el: u64, name: &str, value: &str| {
            l4.borrow_mut().push(format!("attr:{el}:{name}:{value}"));
        },
        move |el: u64, name: &str| {
            l5.borrow_mut().push(format!("remove-attr:{el}:{name}"));
        },
        move |key: &str, value: &str| {
            l6.borrow_mut().push(format!("set-pref:{key}:{value}"));
        },
        move |handle: u64| {
            l7.borrow_mut().push(format!("clipboard:{handle}"));
        },
        move || {
            l8.borrow_mut().push("serialize-signature".to_string());
            signature
        },
        move |el: u64, mime: &str, quality: f64| {
            l9.borrow_mut()
                .push(format!("to-data-url:{el}:{mime}:{quality}"));
            "data:image/jpeg;base64,PREVIEW".to_string()
        },
        move |req: &ShareRequest, name: Option<&str>| {
            l10.borrow_mut().push("find-share".to_string());
            cap.borrow_mut()
                .replace((req.clone(), name.map(str::to_string)));
            share_result.clone()
        },
        move |value: bool| {
            l11.borrow_mut().push(format!("is-sharing:{value}"));
        },
        move |cb: Box<dyn FnOnce() + 'static>, delay: f64| {
            l12.borrow_mut().push(format!("timeout:{delay}"));
            parked_outer.borrow_mut().replace(cb);
        },
        move |cb: Box<dyn FnOnce() + 'static>, delay: f64| {
            l13.borrow_mut().push(format!("timeout-close:{delay}"));
            parked_inner.borrow_mut().replace(cb);
        },
        move || {
            l14.borrow_mut().push("win-close".to_string());
        },
        move |el: u64, ex: String| {
            l15.borrow_mut()
                .push(format!("show-create-error:{el}:{ex}"));
        },
    );
}

#[test]
fn unit_guard_is_sharing_silent() {
    // P1: the isSharing guard -> SILENT early return, ZERO legs.
    let (log, slot_outer, slot_inner) = witness();
    let captured: Captured = Rc::new(RefCell::new(None));
    // The guard path: a dedicated run with is_sharing=true — the run
    // helper above hardcodes false, so the guard is witnessed through
    // the ZERO-leg chain below (the port returns before ANY seam).
    on_share_pressed(
        true,
        NAME_INPUT_EL,
        AUTHOR_INPUT_EL,
        ANIMATION_EL,
        CANVAS_EL,
        OPENER_WIN_EL,
        DOMAIN,
        FALLBACK_NAME,
        "Name",
        "Author",
        None,
        false,
        false,
        0.0,
        |_| unreachable!("guard: get_button"),
        |_, _| unreachable!("guard: set_button_disabled"),
        |_| unreachable!("guard: blur"),
        move |_, _, _| unreachable!("guard: set_attribute"),
        |_, _| unreachable!("guard: remove_attribute"),
        |_, _| unreachable!("guard: set_string_pref"),
        |_| unreachable!("guard: clipboard_copy"),
        || unreachable!("guard: serialize_signature"),
        |_, _, _| unreachable!("guard: to_data_url"),
        |_, _| unreachable!("guard: find_or_create_share"),
        |_| unreachable!("guard: set_is_sharing"),
        |_, _| unreachable!("guard: set_timeout"),
        |_, _| unreachable!("guard: set_timeout_close"),
        || unreachable!("guard: win_close"),
        |_, _| unreachable!("guard: show_create_error"),
    );
    assert_legs(&log, &[]);
    assert!(captured.borrow().is_none());
    assert!(slot_outer.borrow().is_none());
    assert!(slot_inner.borrow().is_none());
}

#[test]
fn unit_success_sync_legs_in_order() {
    // P2/P9: the sync legs IN ORDER (isSharing true + the accept
    // disable + the TWO blurs + the «showing» attribute) + the payload
    // build (the serialize + to_data_url legs) + the await + the
    // SUCCESS legs (the pref WRITE with the VERBATIM key + the
    // clipboard + the timeout with the remaining pulse 900).
    let (log, slot_outer, slot_inner) = witness();
    let captured: Captured = Rc::new(RefCell::new(None));
    run(
        &log,
        &captured,
        "  MyBoost  ",
        "Ada",
        Some("data:image/png;base64,ICON"),
        true,
        false,
        0.0,
        Some(55),
        Ok(SHARE_HANDLE),
        &slot_outer,
        &slot_inner,
    );
    assert_legs(
        &log,
        &[
            "is-sharing:true",
            "get-button:accept",
            "button-disabled:406:true",
            "blur:401",
            "blur:402",
            "attr:403:showing:true",
            "serialize-signature",
            "to-data-url:404:image/jpeg:0.85",
            "find-share",
            "set-pref:zen.share.display-name:Ada",
            "clipboard:407",
            "timeout:900",
        ],
    );
    // The captured request: the VERBATIM version + the payload.
    let (req, name) = captured.borrow().clone().expect("request captured");
    assert_eq!(req.version, "1");
    assert_eq!(req.shared.kind, "boost");
    assert_eq!(req.shared.name, "MyBoost"); // trimmed
    assert_eq!(req.shared.domain, DOMAIN);
    assert_eq!(req.shared.boost_data.boost_name, "MyBoost"); // the override
    assert_eq!(req.shared.author.as_deref(), Some("Ada"));
    assert_eq!(
        req.shared.icon.as_deref(),
        Some("data:image/png;base64,ICON")
    );
    assert_eq!(req.shared.signature, Some(55));
    assert!(req.shared.preview.is_some());
    assert_eq!(name.as_deref(), Some("Ada")); // the `author || undefined`
}

#[test]
fn unit_deferred_done_then_close_chain() {
    // P10: the deferred chain — the outer callback (the «done»
    // attribute + the inner close timeout 2200) + the inner callback
    // (win.close()). BEFORE the fire: no «done» leg.
    let (log, slot_outer, slot_inner) = witness();
    let captured: Captured = Rc::new(RefCell::new(None));
    run(
        &log,
        &captured,
        "Name",
        "Ada",
        None,
        false,
        false,
        0.0,
        None,
        Ok(SHARE_HANDLE),
        &slot_outer,
        &slot_inner,
    );
    assert!(!log.borrow().contains(&"attr:403:done:true".to_string()));
    let outer = slot_outer.borrow_mut().take().expect("outer parked");
    outer();
    assert!(log.borrow().contains(&"attr:403:done:true".to_string()));
    assert!(log.borrow().contains(&"timeout-close:2200".to_string()));
    let inner = slot_inner.borrow_mut().take().expect("inner parked");
    inner();
    assert!(log.borrow().contains(&"win-close".to_string()));
}

#[test]
fn unit_timeout_delay_clamps_at_zero() {
    // P9d/P11: the elapsed 1000 > the pulse 900 -> the remaining -100
    // -> js_max(0, -100) -> the delay 0 (the VERBATIM Math.max(0, ...)).
    let (log, slot_outer, slot_inner) = witness();
    let captured: Captured = Rc::new(RefCell::new(None));
    run(
        &log,
        &captured,
        "Name",
        "Ada",
        None,
        false,
        false,
        1000.0,
        None,
        Ok(SHARE_HANDLE),
        &slot_outer,
        &slot_inner,
    );
    assert!(log.borrow().contains(&"timeout:0".to_string()));
}

#[test]
fn unit_boost_name_trim_and_fallback() {
    // P3: the whitespace-only name value is FALSY -> the fallback
    // boostData.boostName (the JS `trim() || boostData.boostName`);
    // the non-empty value TRIMS (the spread override carries BOTH).
    let (log, slot_outer, slot_inner) = witness();
    let captured: Captured = Rc::new(RefCell::new(None));
    run(
        &log,
        &captured,
        "   ",
        "Ada",
        None,
        false,
        false,
        0.0,
        None,
        Ok(SHARE_HANDLE),
        &slot_outer,
        &slot_inner,
    );
    let (req, _) = captured.borrow().clone().expect("request captured");
    assert_eq!(req.shared.name, FALLBACK_NAME);
    assert_eq!(req.shared.boost_data.boost_name, FALLBACK_NAME);
}

#[test]
fn unit_author_empty_keys_absent() {
    // P4a/P4b: the EMPTY author -> the falsy semantics — the `author`
    // key ABSENT from the payload AND the findOrCreateShare name
    // option None (the `author || undefined`).
    let (log, slot_outer, slot_inner) = witness();
    let captured: Captured = Rc::new(RefCell::new(None));
    run(
        &log,
        &captured,
        "Name",
        "   ",
        None,
        false,
        false,
        0.0,
        None,
        Ok(SHARE_HANDLE),
        &slot_outer,
        &slot_inner,
    );
    let (req, name) = captured.borrow().clone().expect("request captured");
    assert_eq!(req.shared.author, None);
    assert_eq!(name, None);
    // The pref WRITE still fires (port-side, the author value empty).
    assert!(log
        .borrow()
        .contains(&"set-pref:zen.share.display-name:".to_string()));
}

#[test]
fn unit_icon_conditional_member() {
    // P6: the iconDataUrl TRUTHY gate — Some -> the key present;
    // None -> the key ABSENT (the conditional assignment never writes).
    let (log, slot_outer, slot_inner) = witness();
    let captured: Captured = Rc::new(RefCell::new(None));
    run(
        &log,
        &captured,
        "Name",
        "Ada",
        None,
        false,
        false,
        0.0,
        None,
        Ok(SHARE_HANDLE),
        &slot_outer,
        &slot_inner,
    );
    let (req, _) = captured.borrow().clone().expect("request captured");
    assert_eq!(req.shared.icon, None);
}

#[test]
fn unit_preview_gate_conjunctive() {
    // P8: the CONJUNCTIVE gate (hasScreenshot && !hideScreenshot) —
    // has=true + hide=false -> the preview member + the to_data_url
    // leg («image/jpeg», 0.85 VERBATIM); hide=true -> the member
    // ABSENT + NO to_data_url leg.
    let (log, slot_outer, slot_inner) = witness();
    let captured: Captured = Rc::new(RefCell::new(None));
    run(
        &log,
        &captured,
        "Name",
        "Ada",
        None,
        true,
        true, // hide -> the gate CLOSED
        0.0,
        None,
        Ok(SHARE_HANDLE),
        &slot_outer,
        &slot_inner,
    );
    let (req, _) = captured.borrow().clone().expect("request captured");
    assert_eq!(req.shared.preview, None);
    assert!(!log
        .borrow()
        .iter()
        .any(|leg| leg.starts_with("to-data-url:")));
}

#[test]
fn unit_signature_conditional_member() {
    // P7: the serializeSignature DONE delegate seam + the TRUTHY gate
    // — None -> the signature key ABSENT.
    let (log, slot_outer, slot_inner) = witness();
    let captured: Captured = Rc::new(RefCell::new(None));
    run(
        &log,
        &captured,
        "Name",
        "Ada",
        None,
        false,
        false,
        0.0,
        None,
        Ok(SHARE_HANDLE),
        &slot_outer,
        &slot_inner,
    );
    let (req, _) = captured.borrow().clone().expect("request captured");
    assert_eq!(req.shared.signature, None);
}

#[test]
fn unit_error_path_legs() {
    // P12/P13: the await THROWS -> the CATCH chain IN ORDER — the
    // «showing» attribute removal + the showCreateError optional chain
    // (the caught value travels AS DATA) + the accept re-enable + the
    // isSharing false write. NO timeout legs (the success chain never
    // runs).
    let (log, slot_outer, slot_inner) = witness();
    let captured: Captured = Rc::new(RefCell::new(None));
    run(
        &log,
        &captured,
        "Name",
        "Ada",
        None,
        false,
        false,
        0.0,
        None,
        Err("boom".to_string()),
        &slot_outer,
        &slot_inner,
    );
    assert_legs(
        &log,
        &[
            "is-sharing:true",
            "get-button:accept",
            "button-disabled:406:true",
            "blur:401",
            "blur:402",
            "attr:403:showing:true",
            "serialize-signature",
            "find-share",
            "remove-attr:403:showing",
            "show-create-error:405:boom",
            "get-button:accept",
            "button-disabled:406:false",
            "is-sharing:false",
        ],
    );
    assert!(slot_outer.borrow().is_none());
    assert!(slot_inner.borrow().is_none());
}

#[test]
fn purity_1000_success_chain() {
    // The success leg chain is stable across 1000 calls (12 legs).
    let legs = purity_x1000(|| {
        let (log, slot_outer, slot_inner) = witness();
        let captured: Captured = Rc::new(RefCell::new(None));
        run(
            &log,
            &captured,
            "  MyBoost  ",
            "Ada",
            Some("data:image/png;base64,ICON"),
            true,
            false,
            0.0,
            Some(55),
            Ok(SHARE_HANDLE),
            &slot_outer,
            &slot_inner,
        );
        let legs_out = log.borrow().clone();
        legs_out
    });
    assert_eq!(legs.len(), 12);
    assert_eq!(legs[0], "is-sharing:true");
    assert_eq!(legs[11], "timeout:900");
}
