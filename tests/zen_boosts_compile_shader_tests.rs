// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#compileShader(gl, source, type)` —
// `src/zen/boosts/ZenZapDissolve.sys.mjs:285` (Q0632 — size 13, SYNC):
// the FOUR-leg order (create → shaderSource → compile → the status check);
// the SUCCESS path returns the handle (Some); the FAILURE path runs the
// console.error leg with the VERBATIM message "Shader compilation failure:"
// (the info log reads BEFORE the error call) + deleteShader + None. Pins
// from probe b254_probe.js S1–S7 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::{compile_shader, Shader};
use std::cell::RefCell;

fn run(order: &RefCell<Vec<String>>, status: bool, log: &str) -> Option<Shader> {
    compile_shader(
        "src",
        1,
        |ty| {
            order.borrow_mut().push(format!("create:{ty}"));
            Shader
        },
        |_, source| order.borrow_mut().push(format!("source:{source:?}")),
        |_| order.borrow_mut().push("compile".to_string()),
        |_| status,
        |_| log.to_string(),
        |_| order.borrow_mut().push("delete".to_string()),
        |msg, log| order.borrow_mut().push(format!("error:{msg:?}:{log}")),
    )
}

#[test]
fn unit_success_order_and_return() {
    // S1: the create → source → compile order + the Some(handle) return.
    let order = RefCell::new(Vec::<String>::new());
    let got = run(&order, true, "");
    assert!(got.is_some());
    assert_eq!(
        *order.borrow(),
        vec!["create:1", "source:\"src\"", "compile"]
    );
}

#[test]
fn unit_failure_error_delete_null() {
    // S2: the failure path — the error leg (VERBATIM message + the log) +
    // the delete leg + the None return.
    let order = RefCell::new(Vec::<String>::new());
    let got = run(&order, false, "log text");
    assert!(got.is_none());
    assert_eq!(
        *order.borrow(),
        vec![
            "create:1",
            "source:\"src\"",
            "compile",
            "error:\"Shader compilation failure:\":log text",
            "delete",
        ]
    );
}

#[test]
fn unit_error_message_verbatim() {
    // S3: the console.error message VERBATIM port-side — the exact bytes.
    let seen = RefCell::new(String::new());
    compile_shader(
        "s",
        0,
        |_| Shader,
        |_, _| (),
        |_| (),
        |_| false,
        |_| "L".to_string(),
        |_| (),
        |msg, _| *seen.borrow_mut() = msg.to_string(),
    );
    assert_eq!(seen.borrow().as_str(), "Shader compilation failure:");
}

#[test]
fn unit_info_log_before_error_call() {
    // S3b: the info log reads BEFORE the error call (the argument
    // evaluation order — the log leg precedes the error leg).
    let order = RefCell::new(Vec::<String>::new());
    compile_shader(
        "s",
        0,
        |_| Shader,
        |_, _| order.borrow_mut().push("source".to_string()),
        |_| order.borrow_mut().push("compile".to_string()),
        |_| false,
        |_| {
            order.borrow_mut().push("log".to_string());
            "L".to_string()
        },
        |_| order.borrow_mut().push("delete".to_string()),
        |_, _| order.borrow_mut().push("error".to_string()),
    );
    let legs = order.borrow();
    let log_pos = legs.iter().position(|l| l == "log").expect("log leg");
    let err_pos = legs.iter().position(|l| l == "error").expect("error leg");
    assert!(log_pos < err_pos, "the log reads before the error call");
}

#[test]
fn unit_success_no_delete() {
    // S4: the success path — NO delete leg (the failure-only leg).
    let order = RefCell::new(Vec::<String>::new());
    run(&order, true, "");
    assert!(!order.borrow().contains(&"delete".to_string()));
}

#[test]
fn unit_type_and_source_flow() {
    // S5/S6: the type flows into createShader; the source into
    // shaderSource.
    let order = RefCell::new(Vec::<String>::new());
    compile_shader(
        "vert-src",
        9,
        |ty| {
            order.borrow_mut().push(format!("create:{ty}"));
            Shader
        },
        |_, source| order.borrow_mut().push(format!("source:{source}")),
        |_| (),
        |_| true,
        |_| String::new(),
        |_| (),
        |_, _| (),
    );
    assert_eq!(order.borrow()[0], "create:9");
    assert_eq!(order.borrow()[1], "source:vert-src");
}

#[test]
fn unit_status_matrix_reference() {
    // S7: the status matrix matches the independent reference — the legs
    // + the return per status.
    for status in [true, false] {
        let order = RefCell::new(Vec::<String>::new());
        let got = run(&order, status, "L");
        let expect: Vec<String> = if status {
            vec!["create:1".into(), "source:\"src\"".into(), "compile".into()]
        } else {
            vec![
                "create:1".into(),
                "source:\"src\"".into(),
                "compile".into(),
                "error:\"Shader compilation failure:\":L".into(),
                "delete".into(),
            ]
        };
        assert_eq!(*order.borrow(), expect, "status {status}");
        assert_eq!(got.is_some(), status, "status {status}");
    }
}

#[test]
fn purity_1000_status_matrix() {
    // Purity x1000: the leg sequence + the return match the independent
    // reference over the spread — stable answers, no drift.
    for i in 0..1000 {
        let status = i % 2 == 0;
        let order = RefCell::new(Vec::<String>::new());
        let got = run(&order, status, &format!("log{i}"));
        assert_eq!(got.is_some(), status, "case {i}");
        let legs = order.borrow();
        assert_eq!(legs.len(), if status { 3 } else { 5 }, "case {i}");
        if !status {
            assert!(legs[3].contains("Shader compilation failure:"), "case {i}");
            assert!(legs[3].contains(&format!("log{i}")), "case {i}");
            assert_eq!(legs[4], "delete", "case {i}");
        }
    }
}
