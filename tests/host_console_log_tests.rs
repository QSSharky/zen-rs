// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Integration-phase LAYER 3 tests — the console group 5 adapter
// (src/host/console_log.rs): the console write log. The adapter
// SERVES the recorded console legs as the seams the ports take
// (the shapes VERIFIED at the call sites — the INTEGRATION-6
// lesson; the semantics read from the JS mirrors); these tests
// witness the wiring END-TO-END: adapter -> DONE port ->
// recorded/expected observable. Witness pins: the log_error /
// console_error port names MERGE (the SAME JS console.error —
// the observable is the arg sequence, NOT the port-side name);
// the args ride VERBATIM in call order (the message literals are
// PORT-OWNED domains); the caught exception travels AS DATA
// (P5c — never rethrown) and the loop CONTINUES (P2b); console.warn
// is the SEPARATE JS method (the Warn action).

use rewritten_rust::host::console_log::{ConsoleAction, ConsoleLog};
use rewritten_rust::zen::welcome::init_specific_engine;
use std::cell::RefCell;

#[test]
fn error_single_message_verbatim() {
    // The ONE-arg catch leg (welcome/welcome_ops.rs:275 —
    // console.error(e)): the caught exception travels AS DATA
    // (P5c) — the log records it VERBATIM.
    let log = ConsoleLog::new();
    log.log_error_seam()("clone boom".to_owned());
    assert_eq!(
        log.actions(),
        vec![ConsoleAction::Error {
            args: vec!["clone boom".to_owned()],
        }],
        "the error travels AS DATA — VERBATIM"
    );
}

#[test]
fn error_pair_and_triple_arities() {
    // The TWO-arg leg (spaces/manager_getters.rs:2619 —
    // «gZenWorkspaces: Error changing workspace» + e) and the
    // THREE-arg leg (kbs/shortcuts.rs:560 default_binding_of —
    // the L10N_ERROR_PREFIX + the l10n id + the error).
    let log = ConsoleLog::new();
    log.log_error_pair_seam()(
        "gZenWorkspaces: Error changing workspace",
        "disk".to_owned(),
    );
    log.log_error_triple_seam()("prefix", "l10n.id", "boom".to_owned());
    assert_eq!(
        log.actions(),
        vec![
            ConsoleAction::Error {
                args: vec![
                    "gZenWorkspaces: Error changing workspace".to_owned(),
                    "disk".to_owned(),
                ],
            },
            ConsoleAction::Error {
                args: vec!["prefix".to_owned(), "l10n.id".to_owned(), "boom".to_owned()],
            },
        ],
        "the args ride VERBATIM in call order"
    );
}

#[test]
fn log_error_and_console_error_merge() {
    // The port NAMES differ (log_error / console_error) — the JS
    // method is the SAME console.error: the log MERGES by arity
    // (the observable is the arg sequence). The ONE-arg legs of
    // both shapes produce the SAME action; the console_error
    // TWO-arg leg (boosts/zap_dissolve.rs:347 — «Shader
    // compilation failure:» + the info log) too.
    let log = ConsoleLog::new();
    log.log_error_seam()("via-log".to_owned());
    log.console_error_seam()("via-console");
    log.console_error_pair_seam()("Shader compilation failure:", "log text");
    assert_eq!(
        log.actions(),
        vec![
            ConsoleAction::Error {
                args: vec!["via-log".to_owned()],
            },
            ConsoleAction::Error {
                args: vec!["via-console".to_owned()],
            },
            ConsoleAction::Error {
                args: vec![
                    "Shader compilation failure:".to_owned(),
                    "log text".to_owned()
                ],
            },
        ],
        "the same JS method — the SAME action regardless of the port name"
    );
}

#[test]
fn warn_is_the_separate_method() {
    // console.warn (boosts/zap_dissolve.rs:1200, boosts/
    // zap_overlay_ops.rs:193) — the SEPARATE JS method: the Warn
    // action, NOT merged with Error.
    let log = ConsoleLog::new();
    log.console_warn_seam()("slow shader");
    log.console_error_seam()("real error");
    assert_eq!(
        log.actions(),
        vec![
            ConsoleAction::Warn {
                args: vec!["slow shader".to_owned()],
            },
            ConsoleAction::Error {
                args: vec!["real error".to_owned()],
            },
        ],
        "warn stays its own method"
    );
}

#[test]
fn order_is_the_observable() {
    // The call ORDER across the methods (the layer-4 report
    // compares the sequence).
    let log = ConsoleLog::new();
    log.console_error_seam()("first");
    log.console_warn_seam()("second");
    log.log_error_seam()("third".to_owned());
    assert!(matches!(
        log.actions().as_slice(),
        [
            ConsoleAction::Error { .. },
            ConsoleAction::Warn { .. },
            ConsoleAction::Error { .. },
        ]
    ));
}

#[test]
fn init_specific_engine_p2b_end_to_end() {
    // The END-TO-END composition (welcome/welcome_ops.rs:271 —
    // init_specific_engine, Q3166): the LOOP over the input
    // engines with PER-ENGINE try/catch isolation (P2b) — the
    // log_error seam IS the adapter; engine 22 FAILS the clone
    // (the error travels AS DATA, P5c — VERBATIM) and the loop
    // CONTINUES: engines 11 and 33 still push (the cloned
    // handles ride the clone stub — the harness role).
    let log = ConsoleLog::new();
    let pushed = RefCell::new(Vec::<u64>::new());
    init_specific_engine(
        &[11, 22, 33],
        |engine| {
            if engine == 22 {
                Err("clone boom".to_owned())
            } else {
                Ok(engine + 100)
            }
        },
        |engine| pushed.borrow_mut().push(engine),
        log.log_error_seam(),
    );
    assert_eq!(
        *pushed.borrow(),
        vec![111, 133],
        "the loop CONTINUES — one failure never aborts the others (P2b)"
    );
    assert_eq!(
        log.actions(),
        vec![ConsoleAction::Error {
            args: vec!["clone boom".to_owned()],
        }],
        "the caught exception travels AS DATA — VERBATIM (P5c)"
    );
}

#[test]
fn clear_resets() {
    // The reset leg (the next run starts empty).
    let log = ConsoleLog::new();
    log.log_error_seam()("x".to_owned());
    log.console_warn_seam()("y");
    log.clear();
    assert!(log.actions().is_empty(), "the log reset");
}
