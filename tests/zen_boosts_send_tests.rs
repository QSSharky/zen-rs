// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#send(messageName, data = null)` —
// `src/zen/boosts/ZenZapBar.mjs:83` (queue row Q0616 — own line, exact,
// no range; size 7): the optional-chaining delivery wrapped in a
// by-design try/catch swallow. Pins from probe b246_probe.js S1–S4
// (Node v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::send;
use std::cell::RefCell;

/// Recording seam: logs (message, data-presence) once per delivery
/// attempt and answers Ok or Err per the supplied disposition.
fn recording_seam<'a>(
    log: &'a RefCell<Vec<String>>,
    succeed: bool,
) -> impl FnOnce(&str, Option<&str>) -> Result<(), String> + 'a {
    move |message: &str, data: Option<&str>| {
        log.borrow_mut().push(format!(
            "{message}|{}",
            if data.is_some() { "data" } else { "null" }
        ));
        if succeed {
            Ok(())
        } else {
            Err("actor destroyed".to_string())
        }
    }
}

/// Independent test reference for the original body
/// (ZenZapBar.mjs:83-89): the optional-chaining guard — the delivery is
/// attempted (and recorded) only when the actor exists; the result is
/// swallowed either way (the reference mirrors the single record).
fn reference_send(
    actor_present: bool,
    message_name: &str,
    data: Option<&str>,
    log: &RefCell<Vec<String>>,
) {
    if actor_present {
        log.borrow_mut().push(format!(
            "{message_name}|{}",
            if data.is_some() { "data" } else { "null" }
        ));
    }
}

#[test]
fn unit_actor_absent_silent() {
    // Probe S1: a null actor is a silent no-op (optional chaining) — the
    // delivery leg never fires.
    send(
        None::<fn(&str, Option<&str>) -> Result<(), String>>,
        "ZenBoost:ZapBarHover",
        Some("s"),
    );
    // No seam to record into — the absence of a panic IS the contract;
    // the reference matrix below witnesses the empty log.
}

#[test]
fn unit_message_and_data_delivered() {
    // Probe S2: the actor present → sendAsyncMessage(messageName, data);
    // the message name and the data presence ride through.
    let log = RefCell::new(Vec::new());
    let seam = recording_seam(&log, true);
    send(Some(seam), "ZenBoost:ZapBarHover", Some("sel"));
    assert_eq!(*log.borrow(), vec!["ZenBoost:ZapBarHover|data".to_string()]);
}

#[test]
fn unit_throw_swallowed() {
    // Probe S3: a throwing send is NOT propagated (the `:87` comment —
    // «The actor was destroyed; nothing to deliver to.»); the call still
    // fired (the log witnesses it) and the port returns () without panic.
    let log = RefCell::new(Vec::new());
    let seam = recording_seam(&log, false);
    send(Some(seam), "ZenBoost:DisableZapMode", None);
    assert_eq!(
        *log.borrow(),
        vec!["ZenBoost:DisableZapMode|null".to_string()]
    );
}

#[test]
fn unit_data_null_default() {
    // Probe S4: the `data = null` default (:83) — None rides as the null
    // payload (on_unhover's shape).
    let log = RefCell::new(Vec::new());
    let seam = recording_seam(&log, true);
    send(Some(seam), "ZenBoost:ZapBarUnhover", None);
    assert_eq!(
        *log.borrow(),
        vec!["ZenBoost:ZapBarUnhover|null".to_string()]
    );
}

#[test]
fn unit_data_value_passthrough() {
    // A supplied payload passes through as Some (on_hover's shape).
    let log = RefCell::new(Vec::new());
    let seam = recording_seam(&log, true);
    send(Some(seam), "ZenBoost:ZapBarUnzap", Some(".selector"));
    assert!(log.borrow()[0].ends_with("|data"));
}

#[test]
fn unit_message_name_verbatim() {
    // The message name is the caller's argument, forwarded verbatim (the
    // port adds no prefix/suffix).
    let log = RefCell::new(Vec::new());
    let seam = recording_seam(&log, true);
    send(Some(seam), "ZenBoost:ZapBarHover", Some("s"));
    assert!(log.borrow()[0].starts_with("ZenBoost:ZapBarHover|"));
}

#[test]
fn unit_return_is_unit_no_panic() {
    // The swallow means the port NEVER surfaces the actor's error — the
    // return is () regardless of the seam disposition (no panic path).
    let log = RefCell::new(Vec::new());
    let ok_seam = recording_seam(&log, true);
    send(Some(ok_seam), "m", None);
    let log2 = RefCell::new(Vec::new());
    let err_seam = recording_seam(&log2, false);
    send(Some(err_seam), "m", None);
    // Both legs ran to completion (the log proves the call fired twice).
    assert_eq!(log.borrow().len(), 1);
    assert_eq!(log2.borrow().len(), 1);
}

#[test]
fn unit_reference_matrix() {
    // The port legs equal the independent reference over the
    // actor × data matrix.
    for actor_present in [false, true] {
        for data in [None, Some("sel")] {
            let port = RefCell::new(Vec::new());
            if actor_present {
                let seam = recording_seam(&port, true);
                send(Some(seam), "m", data);
            } else {
                send(
                    None::<fn(&str, Option<&str>) -> Result<(), String>>,
                    "m",
                    data,
                );
            }
            let reference = RefCell::new(Vec::new());
            reference_send(actor_present, "m", data, &reference);
            assert_eq!(
                *port.borrow(),
                *reference.borrow(),
                "actor_present={actor_present} data={data:?}"
            );
        }
    }
}
