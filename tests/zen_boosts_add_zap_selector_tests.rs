// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::Cell;
use std::rc::Rc;

use rewritten_rust::zen::boosts::{add_zap_selector, ZapSelectorAddPayload};

fn reference_dispatch(
    seen: &Cell<usize>,
    last_mode: &Rc<Cell<Option<String>>>,
    name: &str,
    payload: ZapSelectorAddPayload,
) {
    // Independent test reference for
    // `this.sendQuery("ZenBoost:ZapSelector", { action: "add", selector,
    // domain, mode });` (ZenBoostsChild.sys.mjs:328-333): one call = exactly
    // one dispatch; the payload is rebuilt field-by-field here.
    seen.set(seen.get() + 1);
    assert_eq!(name, "ZenBoost:ZapSelector");
    assert_eq!(payload.action, "add");
    let mut rebuilt = String::from(payload.selector);
    rebuilt.push('|');
    rebuilt.push_str(payload.domain.unwrap_or("<undefined>"));
    rebuilt.push('|');
    rebuilt.push_str(payload.mode);
    last_mode.set(Some(rebuilt));
}

#[test]
fn unit_fixed_name_and_full_payload() {
    // Observed contract: exactly one `sendQuery` under the fixed message
    // name `"ZenBoost:ZapSelector"` (`:328`) with `{ action: "add",
    // selector, domain, mode }` (`:329-332`).
    let calls = Rc::new(Cell::new(0usize));
    let mode_slot: Rc<Cell<Option<String>>> = Rc::new(Cell::new(None));
    let recorder = Rc::clone(&calls);
    let mode_recorder = Rc::clone(&mode_slot);
    add_zap_selector(
        ".zapped",
        Some("example.com"),
        Some("focus"),
        move |name, payload| {
            reference_dispatch(&recorder, &mode_recorder, name, payload);
        },
    );
    assert_eq!(calls.get(), 1);
    assert_eq!(
        mode_slot.take().as_deref(),
        Some(".zapped|example.com|focus")
    );
}

#[test]
fn unit_default_mode_is_zap() {
    // The JS default parameter `mode = "zap"` (`:326`, doc `:324`) —
    // `None` at the delegation resolves to the observed default; the
    // observed one-argument caller `ZenZapOverlayChild.sys.mjs:133` relies
    // on it.
    let seen = Rc::new(Cell::new(Option::<String>::None));
    let recorder = Rc::clone(&seen);
    add_zap_selector(".x", None, None, move |_name, payload| {
        recorder.set(Some(payload.mode.to_string()));
    });
    assert_eq!(seen.take().as_deref(), Some("zap"));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let impl_calls = Rc::new(Cell::new(0usize));
    let impl_mode: Rc<Cell<Option<String>>> = Rc::new(Cell::new(None));
    let f = Rc::clone(&impl_calls);
    let m = Rc::clone(&impl_mode);
    add_zap_selector(
        "#id",
        Some("host.example"),
        Some("zap"),
        move |name, payload| {
            reference_dispatch(&f, &m, name, payload);
        },
    );

    let ref_mode: Rc<Cell<Option<String>>> = Rc::new(Cell::new(None));
    let rf = Rc::new(Cell::new(0usize));
    let rm = Rc::clone(&ref_mode);
    reference_dispatch(
        &rf,
        &rm,
        "ZenBoost:ZapSelector",
        ZapSelectorAddPayload {
            action: "add",
            selector: "#id",
            domain: Some("host.example"),
            mode: "zap",
        },
    );

    assert_eq!(impl_calls.get(), rf.get());
    assert_eq!(impl_mode.take(), ref_mode.take());
}

#[test]
fn edge_empty_selector_and_undefined_domain_forward_verbatim() {
    // Empty string and `None` (JS `undefined` from the `#hostWithoutPort`
    // getter `:195-198`) are plain data at this position — forwarded
    // verbatim, never substituted.
    let seen: Rc<Cell<Option<String>>> = Rc::new(Cell::new(None));
    let recorder = Rc::clone(&seen);
    add_zap_selector("", None, Some("focus"), move |_name, payload| {
        let mut s = String::from("'");
        s.push_str(payload.selector);
        s.push('|');
        s.push_str(payload.domain.unwrap_or("<undefined>"));
        recorder.set(Some(s));
    });
    assert_eq!(seen.take().as_deref(), Some("'|<undefined>"));
}

#[test]
fn edge_repeated_calls_are_independent() {
    // No hidden state, no dedup: every call dispatches exactly once.
    let calls = Rc::new(Cell::new(0usize));
    for mode in [Some("zap"), None, Some("focus")] {
        let recorder = Rc::clone(&calls);
        add_zap_selector(".s", Some("d"), mode, move |_name, _payload| {
            recorder.set(recorder.get() + 1);
        });
    }
    assert_eq!(calls.get(), 3);
}

#[test]
fn security_inert_payloads_are_plain_data() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — selector, domain and mode are plain strings forwarded
    // into the query payload; nothing is resolved, no DOM, no FFI, no
    // command execution, no panic. The `sendQuery` transport is a
    // JSWindowActorChild base-class method (FFI boundary — same as
    // `send_notify` B006); the `#hostWithoutPort` getter's DOM/FFI side
    // (`browsingContext.topWindow.location.host`, `:195-198`) is host state,
    // injected as the computed domain, not fabricated.
    let seen: Rc<Cell<Option<String>>> = Rc::new(Cell::new(None));
    let recorder = Rc::clone(&seen);
    add_zap_selector(
        "<script>alert(1)</script>",
        Some("javascript:alert(1)"),
        Some("; rm -rf /"),
        move |_name, payload| {
            let mut s = String::new();
            s.push_str(payload.selector);
            s.push('|');
            s.push_str(payload.domain.unwrap_or(""));
            s.push('|');
            s.push_str(payload.mode);
            recorder.set(Some(s));
        },
    );
    assert_eq!(
        seen.take().as_deref(),
        Some("<script>alert(1)</script>|javascript:alert(1)|; rm -rf /")
    );
}
