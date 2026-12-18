// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `initialize_elements` —
// `src/zen/boosts/ZenZapDissolve.sys.mjs:188` (Q0629 — size 25, ASYNC: the
// B205/B258 host-resolved-seam convention). Pins from probe b271_probe.js
// I1–I10 (Node v24 host-language reimplementation; NOT original-code runs;
// 26/26 с первого прогона). Хендлы: canvas 101, gl 202, program 303,
// content 404, fragment 505, doc 606.
use rewritten_rust::zen::boosts::zap_dissolve::{create_program, initialize, initialize_elements};
use std::cell::RefCell;

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног + чистоты.
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, new_leg_log, purity_x1000};

const CANVAS: u64 = 101;
const GL: u64 = 202;
const PROGRAM: u64 = 303;

// run_-хелпер (стиль B270): швы строятся ЗДЕСЬ; dims — DOM-состояние canvas
// (set_width/set_height ПИШУТ, canvas_width_read/height_read ЧИТАЮТ
// post-resize — проба I6); gl_null/program — конфигурация сценария.
#[allow(clippy::too_many_arguments)]
fn run_init(
    inner_width: u64,
    inner_height: u64,
    canvas_width: u64,
    canvas_height: u64,
    vert: &str,
    frag: &str,
    dims: &RefCell<(u64, u64)>,
    gl_null: bool,
    program: Option<u64>,
    log: &RefCell<Vec<String>>,
) {
    initialize_elements(
        inner_width,
        inner_height,
        canvas_width,
        canvas_height,
        vert,
        frag,
        |id| {
            log.borrow_mut().push(format!("get-element-by-id:{id}"));
            Some(CANVAS)
        },
        |canvas, ty, opts| {
            let _ = canvas;
            let opt_str: Vec<String> = opts.iter().map(|(k, v)| format!("{k}={v}")).collect();
            log.borrow_mut()
                .push(format!("get-context:{ty}:{}", opt_str.join(",")));
            if gl_null {
                None
            } else {
                Some(GL)
            }
        },
        |gl| {
            log.borrow_mut().push(format!(
                "set-webgl-context:{}",
                if gl.is_some() { "gl" } else { "null" }
            ));
        },
        |msg| log.borrow_mut().push(format!("console-error:{msg}")),
        |canvas, w| {
            log.borrow_mut().push(format!("set-width:{w}"));
            let _ = canvas;
            dims.borrow_mut().0 = w;
        },
        |canvas, h| {
            log.borrow_mut().push(format!("set-height:{h}"));
            let _ = canvas;
            dims.borrow_mut().1 = h;
        },
        |g, x, y, w, h| {
            log.borrow_mut()
                .push(format!("viewport:{g},{x},{y},{w},{h}"))
        },
        |g| log.borrow_mut().push(format!("enable-blend:{g}")),
        |g| log.borrow_mut().push(format!("blend-func:{g}")),
        |g, r, gr, b, a| {
            log.borrow_mut()
                .push(format!("clear-color:{g},{r},{gr},{b},{a}"));
        },
        |canvas| {
            let _ = canvas;
            dims.borrow().0
        },
        |canvas| {
            let _ = canvas;
            dims.borrow().1
        },
        |gl, vert, frag| {
            log.borrow_mut()
                .push(format!("create-program:{gl},{vert},{frag}"));
            program
        },
        |p| {
            log.borrow_mut().push(format!(
                "set-program:{}",
                p.map_or_else(|| "null".to_string(), |v| v.to_string())
            ));
        },
    )
}

// Тест 1 — happy-path полная цепь ног (проба I1): match-размеры → resize
// SILENT; viewport-leg читает 800×600; create-program seam получает VERT/FRAG.
#[test]
fn unit_main_behavior() {
    let log = new_leg_log();
    let dims = RefCell::new((800u64, 600u64));
    run_init(
        800,
        600,
        800,
        600,
        "VERT-SRC",
        "FRAG-SRC",
        &dims,
        false,
        Some(PROGRAM),
        &log,
    );
    assert_legs(
        &log,
        &[
            "get-element-by-id:zen-zap-dissolve-canvas",
            "get-context:webgl:alpha=true,antialias=true,premultipliedAlpha=false",
            "set-webgl-context:gl",
            "enable-blend:202",
            "blend-func:202",
            "clear-color:202,0,0,0,0",
            "viewport:202,0,0,800,600",
            "create-program:202,VERT-SRC,FRAG-SRC",
            "set-program:303",
        ],
    );
}

// Тест 2 — mismatch-размеры (проба I6): resize ПИШЕТ inner-размеры, а
// viewport-leg читает ПОСЛЕ resize (800×600, НЕ stale 100×50 — eager
// pre-read дал бы 100×50); порядок ног resize-ветки: set-width → set-height
// → внутренняя viewport.
#[test]
fn unit_order_or_secondary() {
    let log = new_leg_log();
    let dims = RefCell::new((100u64, 50u64));
    run_init(
        800,
        600,
        100,
        50,
        "VERT-SRC",
        "FRAG-SRC",
        &dims,
        false,
        Some(PROGRAM),
        &log,
    );
    assert_legs(
        &log,
        &[
            "get-element-by-id:zen-zap-dissolve-canvas",
            "get-context:webgl:alpha=true,antialias=true,premultipliedAlpha=false",
            "set-webgl-context:gl",
            "set-width:800",
            "set-height:600",
            "viewport:202,0,0,800,600",
            "enable-blend:202",
            "blend-func:202",
            "clear-color:202,0,0,0,0",
            "viewport:202,0,0,800,600",
            "create-program:202,VERT-SRC,FRAG-SRC",
            "set-program:303",
        ],
    );
}

// Тест 3 — доменные литералы (проба I4/I5): id «zen-zap-dissolve-canvas»
// VERBATIM; options {alpha, antialias, premultipliedAlpha} — keys+values+
// порядок VERBATIM; «webgl» VERBATIM; VERT/FRAG field-reads текут в шов.
#[test]
fn behavioral_domain_reference() {
    let log = new_leg_log();
    let dims = RefCell::new((800u64, 600u64));
    run_init(
        800,
        600,
        800,
        600,
        "MY-VERT",
        "MY-FRAG",
        &dims,
        false,
        Some(PROGRAM),
        &log,
    );
    let got = log.borrow();
    assert_eq!(
        got[0], "get-element-by-id:zen-zap-dissolve-canvas",
        "id literal VERBATIM (probe I5)"
    );
    assert_eq!(
        got[1], "get-context:webgl:alpha=true,antialias=true,premultipliedAlpha=false",
        "options literal VERBATIM in source order (probe I4)"
    );
    assert_eq!(
        got[7], "create-program:202,MY-VERT,MY-FRAG",
        "VERT/FRAG field-reads flow into the await seam (probe I1)"
    );
}

// Тест 4 — null-gl путь (проба I2/I2b/I3): запись #webglContext ПЕРЕД guard
// (null ПИШЕТСЯ); error-сообщение VERBATIM; EARLY return — все хвостовые
// ноги (resize/enable/blend/clear/viewport/create-program/set-program)
// ОТСУТСТВУЮТ.
#[test]
fn edge_guard_boundaries() {
    let log = new_leg_log();
    let dims = RefCell::new((800u64, 600u64));
    run_init(
        800,
        600,
        800,
        600,
        "VERT-SRC",
        "FRAG-SRC",
        &dims,
        true,
        Some(PROGRAM),
        &log,
    );
    assert_legs(
        &log,
        &[
            "get-element-by-id:zen-zap-dissolve-canvas",
            "get-context:webgl:alpha=true,antialias=true,premultipliedAlpha=false",
            "set-webgl-context:null",
            "console-error:WebGL is not supported.",
        ],
    );
}

// Тест 5 — zero-размеры (граница falsy): inner 0×0 == canvas 0×0 → resize
// SILENT (9 ног); clearColor/viewport несут 0,0,0,0 / 0,0 literals PORT-SIDE
// (проба I7).
#[test]
fn edge_falsy_empty() {
    let log = new_leg_log();
    let dims = RefCell::new((0u64, 0u64));
    run_init(
        0,
        0,
        0,
        0,
        "VERT-SRC",
        "FRAG-SRC",
        &dims,
        false,
        Some(PROGRAM),
        &log,
    );
    let got = log.borrow();
    assert_eq!(
        got.len(),
        9,
        "zero dims → resize SILENT (no set-width/height legs)"
    );
    assert_eq!(
        got[5], "clear-color:202,0,0,0,0",
        "clearColor 0,0,0,0 literals (probe I7)"
    );
    assert_eq!(
        got[6], "viewport:202,0,0,0,0",
        "viewport 0,0 literals + zero dims (probe I7)"
    );
}

// Тест 6 — контраст результата create_program seam (проба I8): Some →
// set-program:303; None → set-program:null — запись UNCONDITIONAL (JS
// присваивает, что резолвнулся await, включая null).
#[test]
fn family_contrast() {
    let log_a = new_leg_log();
    let dims_a = RefCell::new((800u64, 600u64));
    run_init(
        800,
        600,
        800,
        600,
        "VERT-SRC",
        "FRAG-SRC",
        &dims_a,
        false,
        Some(PROGRAM),
        &log_a,
    );
    assert_eq!(
        log_a.borrow().last().cloned(),
        Some("set-program:303".to_string()),
        "Some result written"
    );

    let log_b = new_leg_log();
    let dims_b = RefCell::new((800u64, 600u64));
    run_init(
        800, 600, 800, 600, "VERT-SRC", "FRAG-SRC", &dims_b, false, None, &log_b,
    );
    assert_eq!(
        log_b.borrow().last().cloned(),
        Some("set-program:null".to_string()),
        "null result written TOO (unconditional write, probe I8)"
    );
}

// Тест 7 — чистота ×1000 (проба I9): каждый вызов со свежим log/dims — цепь
// ног идентична первому вызову.
#[test]
fn purity_1000_calls() {
    let first = purity_x1000(|| {
        let log = new_leg_log();
        let dims = RefCell::new((800u64, 600u64));
        run_init(
            800,
            600,
            800,
            600,
            "VERT-SRC",
            "FRAG-SRC",
            &dims,
            false,
            Some(PROGRAM),
            &log,
        );
        let legs = log.borrow().clone();
        legs
    });
    assert_eq!(first.len(), 9, "purity: the leg chain is identical x1000");
}

// Тест 8 — CHAIN-WITNESS (§9-шов ЗАКРЫТ end-to-end): initialize (Q0628
// DONE) → initialize_elements (Q0629 — этот порт) → create_program (Q0631 —
// этот батч). Хост wires await-швы в РЕАЛЬНЫЕ порты (форма Q0446 D6:
// шов-замыкание ВЫЗЫВАЕТ порт со свежими записывающими замыканиями — общие
// &RefCell-захваты — Fn-совместимо).
#[test]
fn unit_chain_witness() {
    let log = new_leg_log();
    let dims = RefCell::new((800u64, 600u64));
    // Шов initialize_elements → РЕАЛЬНЫЙ initialize_elements; его
    // create_program seam → РЕАЛЬНЫЙ create_program порт (свежие замыкания).
    let init_elements = || {
        initialize_elements(
            800,
            600,
            800,
            600,
            "VERT-SRC",
            "FRAG-SRC",
            |id| {
                log.borrow_mut().push(format!("get-element-by-id:{id}"));
                Some(CANVAS)
            },
            |canvas, ty, opts| {
                let _ = canvas;
                let opt_str: Vec<String> = opts.iter().map(|(k, v)| format!("{k}={v}")).collect();
                log.borrow_mut()
                    .push(format!("get-context:{ty}:{}", opt_str.join(",")));
                Some(GL)
            },
            |gl| {
                log.borrow_mut().push(format!(
                    "set-webgl-context:{}",
                    if gl.is_some() { "gl" } else { "null" }
                ));
            },
            |msg| log.borrow_mut().push(format!("console-error:{msg}")),
            |canvas, w| {
                log.borrow_mut().push(format!("set-width:{w}"));
                let _ = canvas;
                dims.borrow_mut().0 = w;
            },
            |canvas, h| {
                log.borrow_mut().push(format!("set-height:{h}"));
                let _ = canvas;
                dims.borrow_mut().1 = h;
            },
            |g, x, y, w, h| {
                log.borrow_mut()
                    .push(format!("viewport:{g},{x},{y},{w},{h}"))
            },
            |g| log.borrow_mut().push(format!("enable-blend:{g}")),
            |g| log.borrow_mut().push(format!("blend-func:{g}")),
            |g, r, gr, b, a| {
                log.borrow_mut()
                    .push(format!("clear-color:{g},{r},{gr},{b},{a}"));
            },
            |canvas| {
                let _ = canvas;
                dims.borrow().0
            },
            |canvas| {
                let _ = canvas;
                dims.borrow().1
            },
            // create_program seam → РЕАЛЬНЫЙ create_program (Q0446 D6 форма).
            |gl, vert, frag| {
                log.borrow_mut()
                    .push(format!("create-program-real:{gl},{vert},{frag}"));
                create_program(
                    vert,
                    frag,
                    1,
                    2,
                    |t| {
                        log.borrow_mut().push(format!("create-shader:{t}"));
                        rewritten_rust::zen::boosts::zap_dissolve::Shader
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
                        log.borrow_mut().push("compile-status:ok".to_string());
                        let _ = s;
                        true
                    },
                    |s| {
                        log.borrow_mut().push("shader-info-log".to_string());
                        let _ = s;
                        "SHADER-LOG".to_string()
                    },
                    |s| {
                        log.borrow_mut().push("delete-shader".to_string());
                        let _ = s;
                    },
                    |m, lg| log.borrow_mut().push(format!("console-error:{m}:{lg}")),
                    |m| log.borrow_mut().push(format!("console-error-msg:{m}")),
                    || {
                        log.borrow_mut().push("create-program-fn".to_string());
                        PROGRAM
                    },
                    |p, s| {
                        log.borrow_mut().push(format!("attach-shader:{p}:{s:?}"));
                        let _ = s;
                    },
                    |p| log.borrow_mut().push(format!("link-program:{p}")),
                    |p, s| {
                        log.borrow_mut().push(format!("detach-shader:{p}:{s:?}"));
                        let _ = s;
                    },
                    |p| {
                        log.borrow_mut().push(format!("link-status:{p}"));
                        true
                    },
                    |p| {
                        log.borrow_mut().push(format!("program-info-log:{p}"));
                        "PROG-LOG".to_string()
                    },
                )
            },
            |p| {
                log.borrow_mut().push(format!(
                    "set-program:{}",
                    p.map_or_else(|| "null".to_string(), |v| v.to_string())
                ));
            },
        )
    };
    // initialize (Q0628 DONE) wires свой initialize_elements seam → РЕАЛЬНЫЙ
    // порт выше; ответ — Some(content) (the written-state return, B257).
    let result = initialize(
        false,
        606,
        505,
        |doc| {
            log.borrow_mut()
                .push(format!("insert-anonymous-content:{doc}"));
            404
        },
        |content, frag| {
            log.borrow_mut()
                .push(format!("append-child:{content}:{frag}"))
        },
        init_elements,
        || log.borrow_mut().push("mark-initialized".to_string()),
    );
    assert_eq!(
        result,
        Some(404),
        "initialize returns the content handle (B257 convention)"
    );
    let got = log.borrow();
    // Голова цепи — legs initialize (Q0628).
    assert_eq!(got[0], "insert-anonymous-content:606");
    assert_eq!(got[1], "append-child:404:505");
    // Тело — initialize_elements legs (match-размеры → resize SILENT).
    assert_eq!(got[2], "get-element-by-id:zen-zap-dissolve-canvas");
    assert_eq!(got[8], "viewport:202,0,0,800,600");
    // create_program seam → РЕАЛЬНЫЙ create_program (свежие замыкания — D6).
    assert_eq!(got[9], "create-program-real:202,VERT-SRC,FRAG-SRC");
    assert_eq!(got[10], "create-shader:1");
    assert_eq!(got[11], "shader-source:Shader:VERT-SRC");
    // Хвост — mark_initialized ПОСЛЕДНИЙ (B258: flag write LAST).
    assert_eq!(got[got.len() - 1], "mark-initialized");
    assert_eq!(got[got.len() - 2], "set-program:303");
}
