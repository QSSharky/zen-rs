// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `#sendToZapBar(name, data)` —
// `src/zen/boosts/actors/ZenBoostsChild.sys.mjs:415` (Q0688 — size
// 7): the try-CATCH zap-bar message sender — the GENERIC <D> data
// carrier (the B296 precedent — the call sites build DIFFERENT
// payloads: { visible: true } / ZapBarUpdatePayload). QUIRK
// RECORDING: the JS catch-drop path (the destroyed-actor silence,
// probe U3b) is HOST-SIDE — the Rust seams are TOTAL, the port
// body = the single call; the drop path is therefore NOT
// testable at the port level (recorded — the seam adaptation).
// Pins from probe b300_probe.js U3a-U3d (21/21; Node v24
// host-language reimplementation with deterministic mocks). The
// test bin is WRITTEN MANUALLY — the generator regex does not
// match the generic signature (the B296 lesson).

use std::cell::RefCell;

use rewritten_rust::zen::boosts::send_to_zap_bar;

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног +
// чистоты (синхронный шов — обычный RefCell, new_leg_log).
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, new_leg_log, purity_x1000};

/// The MOCKED run — the send_async_message seam logs (name, data
/// via Debug).
fn run_mocked<D: std::fmt::Debug>(log: &RefCell<Vec<String>>, name: &str, data: D) {
    send_to_zap_bar(name, data, |n, d| {
        log.borrow_mut().push(format!("msg:{n}:{d:?}"));
    });
}

// T1 (U3a) — the name + data passthrough (the string payload rides
// VERBATIM; NO return).
#[test]
fn unit_name_data_passthrough() {
    let log = new_leg_log();
    run_mocked(&log, "ZenBoost:ZapBarState", "payload".to_string());
    assert_legs(&log, &[r#"msg:ZenBoost:ZapBarState:"payload""#]);
}

// T2 (U3d) — the GENERIC numeric carrier (i32 rides).
#[test]
fn behavioral_generic_numeric() {
    let log = new_leg_log();
    run_mocked(&log, "N", 42_i32);
    assert_legs(&log, &["msg:N:42"]);
}

// T3 (U3d) — the GENERIC vec carrier.
#[test]
fn behavioral_generic_vec() {
    let log = new_leg_log();
    run_mocked(&log, "N", vec![1, 2]);
    assert_legs(&log, &["msg:N:[1, 2]"]);
}

// T4 (U3c) — the EMPTY name rides VERBATIM.
#[test]
fn edge_empty_name() {
    let log = new_leg_log();
    run_mocked(&log, "", "x");
    assert_legs(&log, &[r#"msg::"x""#]);
}

// T5 — the seam fires EXACTLY ONCE (the single-call body).
#[test]
fn behavioral_single_call() {
    let log = new_leg_log();
    run_mocked(&log, "N", 1_u8);
    let legs = log.borrow();
    assert_eq!(legs.len(), 1, "the seam fired more than once");
}

// T6 (U3d) — the GENERIC bool carrier (any JS value shape).
#[test]
fn behavioral_bool_payload() {
    let log = new_leg_log();
    run_mocked(&log, "N", true);
    assert_legs(&log, &["msg:N:true"]);
}

// T7 — the PURITY: the numeric matrix ×1000 — identical legs.
#[test]
fn purity_1000_full_sequence() {
    let legs = purity_x1000(|| {
        let log = new_leg_log();
        run_mocked(&log, "N", 7_i32);
        log.into_inner()
    });
    assert_eq!(legs.len(), 1);
    assert_eq!(legs[0], "msg:N:7");
}
