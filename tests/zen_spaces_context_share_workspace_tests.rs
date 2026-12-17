// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `contextShareWorkspace()` —
// `src/zen/spaces/ZenSpaceManager.mjs:3293` (Q2768 — size 5):
// `const workspaceId = this.#contextMenuData?.workspaceId ||
// this.activeWorkspace; gZenShareManager.shareSpace(workspaceId);`
// — the || truthiness fallback + the ambient share FFI leg.
// Citation: ZenSpaceManager.mjs:3293 — the queue row Q2768 (own
// line, exact, no range). Pins from probe b199_probe.js P5 (Node
// v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::context_share_workspace;
use std::cell::Cell;

/// The IN-TEST reference — an independent ||-fallback model.
fn ref_context_share(ctx_id: Option<&str>, active: &str) -> String {
    // JS: this.#contextMenuData?.workspaceId || this.activeWorkspace
    // — || falls back on FALSY (None or the empty string).
    match ctx_id {
        Some(id) if !id.is_empty() => id.to_string(),
        _ => active.to_string(),
    }
}

#[test]
fn unit_ctx_id_wins() {
    // P5: a non-empty context-menu id wins (the || left operand is
    // truthy).
    let shared = std::cell::RefCell::new(String::new());
    context_share_workspace(Some("ws-1".to_string()), "active-ws", |id| {
        *shared.borrow_mut() = id;
    });
    assert_eq!(*shared.borrow(), "ws-1");
}

#[test]
fn unit_none_falls_back_to_active() {
    // P5: the absent context-menu data (None) — || falls back to
    // the active workspace.
    let shared = std::cell::RefCell::new(String::new());
    context_share_workspace(None, "active-ws", |id| {
        *shared.borrow_mut() = id;
    });
    assert_eq!(*shared.borrow(), "active-ws");
}

#[test]
fn unit_empty_string_falls_back() {
    // P5: the empty string is FALSY in JS — || falls back (the
    // Some("") edge).
    let shared = std::cell::RefCell::new(String::new());
    context_share_workspace(Some(String::new()), "active-ws", |id| {
        *shared.borrow_mut() = id;
    });
    assert_eq!(*shared.borrow(), "active-ws");
}

#[test]
fn unit_zero_string_is_truthy() {
    // P5: "0" is TRUTHY in JS (a non-empty string) — it WINS (the
    // falsiness edge of || is the empty string ONLY, not "0").
    let shared = std::cell::RefCell::new(String::new());
    context_share_workspace(Some("0".to_string()), "active-ws", |id| {
        *shared.borrow_mut() = id;
    });
    assert_eq!(*shared.borrow(), "0");
}

#[test]
fn unit_share_called_exactly_once() {
    // One call in — one shareSpace out (no duplication).
    let calls = Cell::new(0);
    context_share_workspace(Some("ws".to_string()), "act", |_| {
        calls.set(calls.get() + 1);
    });
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_security_long_unicode_ids_no_panic() {
    // Security pin: long/unicode ids flow through unchanged (the
    // port performs no transformation on the winning operand).
    let long = "w".repeat(10000);
    let shared = std::cell::RefCell::new(String::new());
    context_share_workspace(Some(long.clone()), "act", |id| {
        *shared.borrow_mut() = id;
    });
    assert_eq!(*shared.borrow(), long);
    let unicode = "воркспейс-тест";
    context_share_workspace(Some(unicode.to_string()), "act", |id| {
        *shared.borrow_mut() = id;
    });
    assert_eq!(*shared.borrow(), unicode);
}

#[test]
fn family_pair_share_module_gate() {
    // Family pin: the share module family — zen::share::enabled
    // (the private-window gate port, share/lib.rs:43) and this
    // context action (the shareSpace leg): the share module carries
    // both the gate and the action ports; this port's distinct
    // shape: the ||-resolved id reaches the FFI seam.
    let gate = rewritten_rust::zen::share::enabled(false);
    assert!(gate); // not a private window -> enabled
    let shared = std::cell::RefCell::new(String::new());
    context_share_workspace(None, "act", |id| {
        *shared.borrow_mut() = id;
    });
    assert_eq!(*shared.borrow(), "act");
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every (ctx-id, active) shape matches the
    // independent reference — stable answers, no drift.
    for i in 0..1000 {
        let ctx = match i % 4 {
            0 => Some(format!("w{i}")),
            1 => None,
            2 => Some(String::new()),
            _ => Some("0".to_string()),
        };
        let active = "act";
        let expect = ref_context_share(ctx.as_deref(), active);
        let actual = std::cell::RefCell::new(String::new());
        context_share_workspace(ctx, active, |id| {
            *actual.borrow_mut() = id;
        });
        assert_eq!(*actual.borrow(), expect, "case {i}");
    }
}
