// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::Cell;

use rewritten_rust::zen::glance::{
    handle_main_command_set, DetachedGlanceHost, GlanceCloseOptions, GlanceNode,
};

fn node(identity: u64) -> GlanceNode {
    GlanceNode { identity }
}

fn host() -> Option<DetachedGlanceHost> {
    Some(DetachedGlanceHost { browser: node(7) })
}

#[derive(Default)]
struct CallLog {
    close_detached: Cell<u64>,
    close_glance: Cell<u64>,
    close_glance_on_tab_close: Cell<Option<bool>>,
    split: Cell<u64>,
}

impl CallLog {
    fn totals(&self) -> (u64, u64, u64) {
        (
            self.close_detached.get(),
            self.close_glance.get(),
            self.split.get(),
        )
    }
}

#[derive(Debug, PartialEq)]
enum Dispatch {
    CloseDetached,
    CloseGlance(bool),
    Split,
    NoHandler,
}

fn reference_dispatch(command_id: &str, detached_present: bool) -> Dispatch {
    // Independent test reference for the `commandHandlers` map shape
    // (ZenGlanceManager.mjs:247-253): an enum-returning model of the key
    // lookup instead of closures — the two fixed keys, the `#detached`
    // truthiness branch, and the unknown-key `if (handler)` skip.
    match command_id {
        "cmd_zenGlanceClose" => {
            if detached_present {
                Dispatch::CloseDetached
            } else {
                Dispatch::CloseGlance(true)
            }
        }
        "cmd_zenGlanceSplit" => Dispatch::Split,
        _ => Dispatch::NoHandler,
    }
}

fn dispatch_to_log(command_id: &str, detached: Option<DetachedGlanceHost>, log: &CallLog) {
    handle_main_command_set(
        command_id,
        detached,
        || log.close_detached.set(log.close_detached.get() + 1),
        |options| {
            log.close_glance.set(log.close_glance.get() + 1);
            log.close_glance_on_tab_close
                .set(Some(options.on_tab_close));
        },
        || log.split.set(log.split.get() + 1),
    );
}

#[test]
fn unit_close_command_with_detached_host_calls_close_detached() {
    // Observed contract (`:248-251`): `cmd_zenGlanceClose` with a truthy
    // `#detached` selects `this.closeDetachedGlance()` (no arguments).
    let log = CallLog::default();
    dispatch_to_log("cmd_zenGlanceClose", host(), &log);
    assert_eq!(log.totals(), (1, 0, 0));
}

#[test]
fn unit_close_command_without_detached_host_calls_close_glance_with_true() {
    // `cmd_zenGlanceClose` with `#detached` null (`:67`/`:204`) selects
    // `this.closeGlance({ onTabClose: true })` — the observed argument
    // member is pinned.
    let log = CallLog::default();
    dispatch_to_log("cmd_zenGlanceClose", None, &log);
    assert_eq!(log.totals(), (0, 1, 0));
    assert_eq!(log.close_glance_on_tab_close.get(), Some(true));
}

#[test]
fn unit_split_command_calls_split_glance() {
    // `cmd_zenGlanceSplit` (`:252`) → `this.splitGlance()`; the detached
    // state is irrelevant for this key.
    let log = CallLog::default();
    dispatch_to_log("cmd_zenGlanceSplit", host(), &log);
    assert_eq!(log.totals(), (0, 0, 1));
    let log2 = CallLog::default();
    dispatch_to_log("cmd_zenGlanceSplit", None, &log2);
    assert_eq!(log2.totals(), (0, 0, 1));
}

#[test]
fn edge_unknown_empty_and_near_miss_ids_call_nothing() {
    // `commandHandlers[command.id]` for an id outside the two fixed keys
    // is undefined; `if (handler)` skips the call (observed `:255-257`).
    // Near misses: empty string, prefixes, suffixes, case variants, a
    // trailing space — exact key match only.
    for id in [
        "",
        "cmd_zenGlance",
        "cmd_zenGlanceSplit2",
        "cmd_zenGlanceClose ",
        "CMD_ZENGLANCECLOSE",
        "cmd_zenglanceclose",
    ] {
        let log = CallLog::default();
        dispatch_to_log(id, host(), &log);
        assert_eq!(log.totals(), (0, 0, 0), "id={id:?}");
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Grid of ids × detached states; the enum-returning reference models
    // the map lookup and the truthiness branch, the unit the closures.
    let ids = ["cmd_zenGlanceClose", "cmd_zenGlanceSplit", "cmd_other", ""];
    for &id in &ids {
        for detached in [host(), None] {
            let log = CallLog::default();
            dispatch_to_log(id, detached, &log);
            let expected = reference_dispatch(id, detached.is_some());
            let got = match expected {
                Dispatch::CloseDetached => (1, 0, 0),
                Dispatch::CloseGlance(on_tab_close) => {
                    assert_eq!(log.close_glance_on_tab_close.get(), Some(on_tab_close));
                    (0, 1, 0)
                }
                Dispatch::Split => (0, 0, 1),
                Dispatch::NoHandler => (0, 0, 0),
            };
            assert_eq!(log.totals(), got, "id={id:?}");
        }
    }
}

#[test]
fn purity_and_security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — this unit's `command_id` is a real `&str` surface:
    // each payload misses both fixed keys, so no handler fires (exact key
    // match, no coercion, no parsing). Repeated dispatches with fresh logs
    // agree (no hidden state). The three manager methods are injected as
    // closures (host state, not fabricated); `event.target` beyond a
    // command element is unobserved (recorded). No DOM, no FFI, no command
    // execution, no panic.
    for payload in ["<script>alert(1)</script>", "javascript:", "; rm -rf /"] {
        let log = CallLog::default();
        dispatch_to_log(payload, host(), &log);
        assert_eq!(log.totals(), (0, 0, 0), "payload={payload:?}");
        let log2 = CallLog::default();
        dispatch_to_log(payload, None, &log2);
        assert_eq!(log2.totals(), (0, 0, 0), "payload={payload:?}");
    }
    // The valid keys still dispatch after inert traffic (state-free).
    let log = CallLog::default();
    dispatch_to_log("cmd_zenGlanceSplit", None, &log);
    assert_eq!(log.totals(), (0, 0, 1));
    // The options carrier shape is pinned for the close path.
    let options = GlanceCloseOptions { on_tab_close: true };
    assert_eq!(options.on_tab_close, true);
}
