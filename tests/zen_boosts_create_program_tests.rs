// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `create_program` —
// `src/zen/boosts/ZenZapDissolve.sys.mjs:242` (Q0631 — size 34, ASYNC WITH
// NO await INSIDE — the PURE async marker, probe P8). Pins from probe
// b271_probe.js P1–P10 (Node v24 host-language reimplementation; NOT
// original-code runs). CHAIN-WITNESS (§9 closure) живёт в файле
// initialize_elements (тест unit_chain_witness — сквозная цепь
// initialize → initialize_elements → create_program). Shader-identity
// position-based (Shader — unit carrier, B257-паттерн): delete/attach/
// detach логируются ПОРЯДКОМ вызова.
use rewritten_rust::zen::boosts::zap_dissolve::{create_program, Shader};
use std::cell::RefCell;

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног + чистоты.
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, new_leg_log, purity_x1000};

const PROGRAM: u64 = 303;

// run_-хелпер (стиль B270): швы строятся ЗДЕСЬ; fail_v/fail_f/link_status —
// конфигурация сценария; счётчики ног — позиция Shader-identity. compile
// legs witness'ят compile_shader Q0632 DIRECT-вызов (тот же модуль — B259):
// create → shaderSource → compile → status (S-серия пинов).
fn run_cp(
    vert: &str,
    frag: &str,
    fail_v: bool,
    fail_f: bool,
    link_status: bool,
    log: &RefCell<Vec<String>>,
) -> Option<u64> {
    let dels = RefCell::new(0u32);
    let attaches = RefCell::new(0u32);
    let detaches = RefCell::new(0u32);
    let status_calls = RefCell::new(0u32);
    create_program(
        vert,
        frag,
        1,
        2,
        |t| {
            log.borrow_mut().push(format!("create-shader:{t}"));
            Shader
        },
        |s, src| {
            log.borrow_mut().push(format!("shader-source:{s:?}:{src}"));
            let _ = s;
        },
        |s| {
            log.borrow_mut().push("compile-shader".to_string());
            let _ = s;
        },
        |s| {
            let _ = s;
            let n = *status_calls.borrow() + 1;
            status_calls.replace(n);
            let fail = if n == 1 { fail_v } else { fail_f };
            log.borrow_mut().push(format!(
                "compile-status:{n}:{}",
                if fail { "fail" } else { "ok" }
            ));
            !fail
        },
        |s| {
            log.borrow_mut().push("shader-info-log".to_string());
            let _ = s;
            "SHADER-LOG".to_string()
        },
        |s| {
            let _ = s;
            let n = *dels.borrow() + 1;
            dels.replace(n);
            log.borrow_mut().push(format!("delete-shader:{n}"));
        },
        |m, lg| log.borrow_mut().push(format!("console-error:{m}:{lg}")),
        |m| log.borrow_mut().push(format!("console-error-msg:{m}")),
        || {
            log.borrow_mut().push("create-program-fn".to_string());
            PROGRAM
        },
        |p, s| {
            let _ = s;
            let n = *attaches.borrow() + 1;
            attaches.replace(n);
            log.borrow_mut().push(format!("attach-shader:{p}:{n}"));
        },
        |p| log.borrow_mut().push(format!("link-program:{p}")),
        |p, s| {
            let _ = s;
            let n = *detaches.borrow() + 1;
            detaches.replace(n);
            log.borrow_mut().push(format!("detach-shader:{p}:{n}"));
        },
        |p| {
            log.borrow_mut().push(format!("link-status:{p}"));
            link_status
        },
        |p| {
            log.borrow_mut().push(format!("program-info-log:{p}"));
            "PROG-LOG".to_string()
        },
    )
}

// Тест 1 — happy-path полная цепь (проба P1): compile V → compile F →
// createProgram → attach×2 → link → detach×2 → delete×2 → status(ok).
#[test]
fn unit_main_behavior() {
    let log = new_leg_log();
    let r = run_cp("VERT-SRC", "FRAG-SRC", false, false, true, &log);
    assert_legs(
        &log,
        &[
            "create-shader:1",
            "shader-source:Shader:VERT-SRC",
            "compile-shader",
            "compile-status:1:ok",
            "create-shader:2",
            "shader-source:Shader:FRAG-SRC",
            "compile-shader",
            "compile-status:2:ok",
            "create-program-fn",
            "attach-shader:303:1",
            "attach-shader:303:2",
            "link-program:303",
            "detach-shader:303:1",
            "detach-shader:303:2",
            "delete-shader:1",
            "delete-shader:2",
            "link-status:303",
        ],
    );
    assert_eq!(r, Some(PROGRAM), "the program handle returns (Some)");
}

// Тест 2 — link-FAILURE порядок (проба P7/P6): detach×2 + delete×2 ПОСЛЕ
// linkProgram и ДО status-check; хвост: program-info-log ЧИТАЕТСЯ ДО
// console-error (argument evaluation order — S2/S3-прецедент).
#[test]
fn unit_order_or_secondary() {
    let log = new_leg_log();
    let r = run_cp("VERT-SRC", "FRAG-SRC", false, false, false, &log);
    let got = log.borrow();
    // P7: detach/delete между link и status.
    assert_eq!(
        &got[11..16],
        &[
            "link-program:303",
            "detach-shader:303:1",
            "detach-shader:303:2",
            "delete-shader:1",
            "delete-shader:2",
        ],
        "detach/delete AFTER link, BEFORE status (probe P7)"
    );
    // P6: log-before-error.
    assert_eq!(
        &got[16..18],
        &["link-status:303", "program-info-log:303"],
        "status check then the info-log read (probe P6)"
    );
    assert_eq!(
        got[18], "console-error:Shader program initializiation failure::PROG-LOG",
        "the error call AFTER the log read (probe P6)"
    );
    // P5: link failure STILL returns the program.
    assert_eq!(r, Some(PROGRAM), "link failure still returns (probe P5)");
}

// Тест 3 — доменные литералы VERBATIM (проба P2/P4): abort-сообщение ТОЧНО;
// typo «initializiation» НЕ исправлен (свидетельство — строка несёт его).
#[test]
fn behavioral_domain_reference() {
    // Abort-сообщение (V-fail).
    let log = new_leg_log();
    run_cp("VERT-SRC", "FRAG-SRC", true, false, true, &log);
    let got = log.borrow();
    assert_eq!(
        got[got.len() - 1],
        "console-error-msg:Program creation aborted: One or more shaders failed to compile.",
        "abort message VERBATIM (probe P2)"
    );
    // Typo-сообщение (link-fail).
    let log2 = new_leg_log();
    run_cp("VERT-SRC", "FRAG-SRC", false, false, false, &log2);
    let got2 = log2.borrow();
    let typo_leg = got2
        .iter()
        .find(|l| l.starts_with("console-error:Shader program"))
        .cloned()
        .expect("the link-failure error leg exists");
    assert!(
        typo_leg.contains("initializiation"),
        "the TYPO is VERBATIM (probe P4): {typo_leg}"
    );
    assert!(
        !typo_leg.contains("initialization"),
        "NOT corrected (probe P4b)"
    );
}

// Тест 4 — guard ||-дизъюнкция (проба P2/P10): V-fail → abort; F-fail →
// abort (F-only failure STILL aborts); both-fail → abort. Все три → None.
#[test]
fn edge_guard_boundaries() {
    let log_v = new_leg_log();
    let r_v = run_cp("VERT-SRC", "FRAG-SRC", true, false, true, &log_v);
    assert_eq!(r_v, None, "V-fail → abort → null (probe P2)");
    assert!(
        log_v
            .borrow()
            .iter()
            .any(|l| l.starts_with("console-error-msg:Program creation aborted")),
        "abort message on V-fail"
    );

    let log_f = new_leg_log();
    let r_f = run_cp("VERT-SRC", "FRAG-SRC", false, true, true, &log_f);
    assert_eq!(r_f, None, "F-fail → abort TOO (||-disjunction, probe P10)");
    assert!(
        log_f
            .borrow()
            .iter()
            .any(|l| l.starts_with("console-error-msg:Program creation aborted")),
        "abort message on F-fail"
    );

    let log_b = new_leg_log();
    let r_b = run_cp("VERT-SRC", "FRAG-SRC", true, true, true, &log_b);
    assert_eq!(r_b, None, "both-fail → abort (probe P3c)");
}

// Тест 5 — LINK_STATUS falsy-граница (проба P5): status=false → typo-leg
// ПИШЕТСЯ, но program ВСЁ РАВНО возвращается (NO early return — JS
// `return program;` UNCONDITIONAL). Квирк — FINDINGS, НЕ чинить.
#[test]
fn edge_falsy_empty() {
    let log = new_leg_log();
    let r = run_cp("VERT-SRC", "FRAG-SRC", false, false, false, &log);
    assert_eq!(
        r,
        Some(PROGRAM),
        "link-fail STILL returns the program (probe P5)"
    );
    let got = log.borrow();
    assert!(
        got.iter()
            .any(|l| l.starts_with("console-error:Shader program initializiation")),
        "the failure leg runs (typo VERBATIM)"
    );
    assert!(
        got.iter().any(|l| l == "program-info-log:303"),
        "the info-log leg runs"
    );
}

// Тест 6 — LEAK-квирк (проба P3/P3b/P3c — FINDINGS, НЕ чинить): при abort
// УСПЕШНЫЙ shader НЕ удаляется (compile_shader удалил ТОЛЬКО упавший —
// early return ПЕРЕД delete-ногами program-секции).
#[test]
fn family_contrast() {
    // V-fail: V удалён внутри compile (1 delete); F — SUCCESS — НЕ удалён (LEAK).
    let log_v = new_leg_log();
    run_cp("VERT-SRC", "FRAG-SRC", true, false, true, &log_v);
    let got_v = log_v.borrow();
    let deletes_v: Vec<&String> = got_v
        .iter()
        .filter(|l| l.starts_with("delete-shader"))
        .collect();
    assert_eq!(
        deletes_v.len(),
        1,
        "V-fail: exactly 1 delete (the internal V-leg, probe P3)"
    );
    assert!(
        !got_v.iter().any(|l| l.starts_with("create-program-fn")),
        "V-fail: NO program legs after abort (probe P3)"
    );

    // F-fail: F удалён внутри compile (1 delete); V — SUCCESS — НЕ удалён (LEAK).
    let log_f = new_leg_log();
    run_cp("VERT-SRC", "FRAG-SRC", false, true, true, &log_f);
    let got_f = log_f.borrow();
    let deletes_f: Vec<&String> = got_f
        .iter()
        .filter(|l| l.starts_with("delete-shader"))
        .collect();
    assert_eq!(
        deletes_f.len(),
        1,
        "F-fail: exactly 1 delete (the internal F-leg, probe P3b)"
    );
    assert!(
        !got_f.iter().any(|l| l.starts_with("create-program-fn")),
        "F-fail: NO program legs after abort (probe P3b)"
    );

    // Both-fail: оба удалены ВНУТРИ compile (2 deletes) — leak'ов нет.
    let log_b = new_leg_log();
    run_cp("VERT-SRC", "FRAG-SRC", true, true, true, &log_b);
    let got_b = log_b.borrow();
    let deletes_b: Vec<&String> = got_b
        .iter()
        .filter(|l| l.starts_with("delete-shader"))
        .collect();
    assert_eq!(
        deletes_b.len(),
        2,
        "both-fail: 2 internal deletes (probe P3c)"
    );
}

// Тест 7 — type-константы + content flow: VERTEX_SHADER/FRAGMENT_SHADER
// type-параметры (1/2) доходят до compile-ног; VERT-SRC компилится ПЕРВЫМ,
// FRAG-SRC — ВТОРЫМ (порядок P1).
#[test]
fn unit_shader_type_flow() {
    let log = new_leg_log();
    run_cp("MY-VERT", "MY-FRAG", false, false, true, &log);
    let got = log.borrow();
    assert_eq!(
        got[0], "create-shader:1",
        "VERTEX_SHADER type rides the parameter"
    );
    assert_eq!(
        got[1], "shader-source:Shader:MY-VERT",
        "vert content FIRST (probe P1)"
    );
    assert_eq!(
        got[4], "create-shader:2",
        "FRAGMENT_SHADER type rides the parameter"
    );
    assert_eq!(
        got[5], "shader-source:Shader:MY-FRAG",
        "frag content SECOND (probe P1)"
    );
}

// Тест 8 — чистота ×1000 (проба P9): каждый вызов со свежим log — цепь ног
// И результат идентичны первому вызову.
#[test]
fn purity_1000_calls() {
    let first = purity_x1000(|| {
        let log = new_leg_log();
        let r = run_cp("VERT-SRC", "FRAG-SRC", false, false, true, &log);
        let legs = log.borrow().clone();
        (legs, r)
    });
    assert_eq!(
        first.0.len(),
        17,
        "purity: the leg chain is identical x1000"
    );
    assert_eq!(
        first.1,
        Some(PROGRAM),
        "purity: the result is identical x1000"
    );
}
