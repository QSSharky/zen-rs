// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `dissolve` —
// `src/zen/boosts/ZenZapDissolve.sys.mjs:488` (Q0639 — size 37, SYNC).
// Pins from probe b274_probe.js D1–D10 (Node v24 host-language
// reimplementation; NOT original-code runs). The CHAIN-WITNESS test
// wires the REAL bind_parameters (Q0635 — the same-batch NS→REAL
// seam; the D6 form). Handles: element=505, capture-canvas=707,
// ctx=808, dissolve-canvas=101, gl=202, program=303, buffer=909.
use rewritten_rust::zen::boosts::zap_dissolve::{bind_parameters, dissolve, UniformLocation};
use std::cell::RefCell;

#[allow(clippy::too_many_arguments)]
fn run_dissolve(
    element: Option<u64>,
    initialized: bool,
    has_triggered: bool,
    inner_width: u64,
    inner_height: u64,
    canvas_width: u64,
    canvas_height: u64,
    webgl_context: Option<u64>,
    scroll_x: f64,
    scroll_y: f64,
    element_rect: impl FnOnce(u64) -> (f64, f64, f64, f64),
    console_warn: impl FnOnce(&str),
    create_element: impl FnOnce(&str) -> u64,
    set_width: impl FnMut(u64, f64),
    set_height: impl FnMut(u64, f64),
    get_context_2d: impl FnOnce(u64) -> u64,
    root_get_element_by_id: impl FnOnce(&str) -> Option<u64>,
    draw_window: impl FnOnce(u64, f64, f64, f64, f64, &str),
    load_texture: impl FnOnce(u64),
    bind_parameters: impl FnOnce(u64),
    set_has_triggered: impl FnOnce(),
    set_on_complete: impl FnOnce(),
    viewport: impl FnOnce(u64, u64, u64, u64, u64),
    set_animation_start_time: impl FnOnce(f64),
    draw_callback: impl FnOnce(f64) + 'static,
    request_animation_frame: impl FnOnce(Box<dyn FnOnce(f64) + 'static>) -> u64,
) {
    dissolve(
        element,
        initialized,
        has_triggered,
        inner_width,
        inner_height,
        canvas_width,
        canvas_height,
        webgl_context,
        scroll_x,
        scroll_y,
        element_rect,
        console_warn,
        create_element,
        set_width,
        set_height,
        get_context_2d,
        root_get_element_by_id,
        draw_window,
        load_texture,
        bind_parameters,
        set_has_triggered,
        set_on_complete,
        viewport,
        set_animation_start_time,
        draw_callback,
        request_animation_frame,
    )
}

// The standard scenario: the witness closures ride the SAME log; the
// handles are the probe's (element=505, capture=707, ctx=808,
// dissolve-canvas=101, gl=202, buffer=909).
struct Scenario {
    element: Option<u64>,
    initialized: bool,
    has_triggered: bool,
    canvas_dims: (u64, u64),
    webgl: Option<u64>,
    scroll: (f64, f64),
    rect: (f64, f64, f64, f64),
}

impl Scenario {
    fn happy() -> Self {
        Scenario {
            element: Some(505),
            initialized: true,
            has_triggered: false,
            canvas_dims: (1024, 768),
            webgl: Some(202),
            scroll: (10.0, 20.0),
            rect: (100.0, 50.0, 800.0, 600.0),
        }
    }
}

fn run(sc: &Scenario, log: &RefCell<Vec<String>>) {
    run_dissolve(
        sc.element,
        sc.initialized,
        sc.has_triggered,
        1920,
        1080,
        sc.canvas_dims.0,
        sc.canvas_dims.1,
        sc.webgl,
        sc.scroll.0,
        sc.scroll.1,
        |el| {
            log.borrow_mut().push(format!("element-rect:{el}"));
            sc.rect
        },
        |msg| log.borrow_mut().push(format!("console-warn:{msg}")),
        |tag| {
            log.borrow_mut().push(format!("create-element:{tag}"));
            707
        },
        |c, w| log.borrow_mut().push(format!("set-width:{c}:{w}")),
        |c, h| log.borrow_mut().push(format!("set-height:{c}:{h}")),
        |cv| {
            log.borrow_mut().push(format!("get-context-2d:{cv}"));
            808
        },
        |id| {
            log.borrow_mut()
                .push(format!("root-get-element-by-id:{id}"));
            Some(101)
        },
        |ctx, x, y, w, h, bg| {
            log.borrow_mut()
                .push(format!("draw-window:{ctx}:{x}:{y}:{w}:{h}:{bg}"))
        },
        |cv| log.borrow_mut().push(format!("load-texture:{cv}")),
        |el| log.borrow_mut().push(format!("bind-parameters:{el}")),
        || log.borrow_mut().push("set-has-triggered".to_string()),
        || log.borrow_mut().push("set-on-complete".to_string()),
        |gl, a, b, c, d| {
            log.borrow_mut()
                .push(format!("viewport:{gl}:{a}:{b}:{c}:{d}"))
        },
        |t| {
            log.borrow_mut()
                .push(format!("set-animation-start-time:{t}"))
        },
        |_| {},
        |_| {
            log.borrow_mut().push("request-animation-frame".to_string());
            55
        },
    );
}

// D1: the happy FULL chain — the latch + on-complete BEFORE the rect
// read; the capture writes; the resize legs (mismatch → writes →
// viewport ON THE WEBGL CONTEXT handle); the drawWindow SUMS
// (110/70) + the bg VERBATIM; loadTexture + bindParameters AFTER the
// draw; the -1 literal; the rAF leg.
#[test]
fn dissolve_happy_full_chain() {
    let log = RefCell::new(Vec::<String>::new());
    run(&Scenario::happy(), &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "set-has-triggered",
            "set-on-complete",
            "element-rect:505",
            "create-element:canvas",
            "set-width:707:800",
            "set-height:707:600",
            "get-context-2d:707",
            "root-get-element-by-id:zen-zap-dissolve-canvas",
            "set-width:101:1920",
            "set-height:101:1080",
            "viewport:202:0:0:1920:1080",
            "draw-window:808:110:70:800:600:rgba(0,0,0,0)",
            "load-texture:707",
            "bind-parameters:505",
            "set-animation-start-time:-1",
            "request-animation-frame",
        ]
    );
}

// D2/D3/D4: the THREE guard legs — each ZERO legs (the guard
// precedes EVERYTHING — SILENT).
#[test]
fn dissolve_guards_silent_zero_legs() {
    let mut sc = Scenario::happy();
    sc.initialized = false;
    let log = RefCell::new(Vec::<String>::new());
    run(&sc, &log);
    assert!(log.borrow().is_empty(), "initialized=false must be SILENT");

    let mut sc = Scenario::happy();
    sc.has_triggered = true;
    let log = RefCell::new(Vec::<String>::new());
    run(&sc, &log);
    assert!(log.borrow().is_empty(), "has_triggered=true must be SILENT");

    let mut sc = Scenario::happy();
    sc.element = None;
    let log = RefCell::new(Vec::<String>::new());
    run(&sc, &log);
    assert!(log.borrow().is_empty(), "element=None must be SILENT");
}

// D5/D6/D7: the zero-size SKIP — the LATCH + on-complete legs PRECEDE
// the warn (quirk: the skip path latches TOO — a second dissolve
// NEVER fires); the message VERBATIM; NO capture-canvas leg.
#[test]
fn dissolve_zero_size_latches_before_warn() {
    for rect in [(100.0, 50.0, 0.0, 600.0), (100.0, 50.0, 800.0, 0.0)] {
        let mut sc = Scenario::happy();
        sc.rect = rect;
        let log = RefCell::new(Vec::<String>::new());
        run(&sc, &log);
        assert_eq!(
            *log.borrow(),
            vec![
                "set-has-triggered",
                "set-on-complete",
                "element-rect:505",
                "console-warn:[ZapDissolve]: element has zero size. Skipping dissolve",
            ],
            "zero-size rect {rect:?} must latch + warn VERBATIM"
        );
    }
}

// D8: the resize SILENT boundary — canvas dims == inner dims → NO
// resize legs (the STRICT !== disjunction — the B271 R1 boundary).
#[test]
fn dissolve_resize_silent_when_dims_equal() {
    let mut sc = Scenario::happy();
    sc.canvas_dims = (1920, 1080);
    let log = RefCell::new(Vec::<String>::new());
    run(&sc, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "set-has-triggered",
            "set-on-complete",
            "element-rect:505",
            "create-element:canvas",
            "set-width:707:800",
            "set-height:707:600",
            "get-context-2d:707",
            "root-get-element-by-id:zen-zap-dissolve-canvas",
            "draw-window:808:110:70:800:600:rgba(0,0,0,0)",
            "load-texture:707",
            "bind-parameters:505",
            "set-animation-start-time:-1",
            "request-animation-frame",
        ]
    );
}

// D9: no-webgl — the resize WRITES ride, the viewport leg does NOT
// (the truthiness guard — the B271 R5 precedent).
#[test]
fn dissolve_resize_without_webgl_skips_viewport() {
    let mut sc = Scenario::happy();
    sc.webgl = None;
    let log = RefCell::new(Vec::<String>::new());
    run(&sc, &log);
    let legs = log.borrow();
    assert!(legs.contains(&"set-width:101:1920".to_string()));
    assert!(legs.contains(&"set-height:101:1080".to_string()));
    assert!(
        !legs.iter().any(|l| l.starts_with("viewport:")),
        "no webgl → NO viewport leg"
    );
}

// D1-sums: the drawWindow SUMS with DIFFERENT scroll values —
// rect.left + scrollX / rect.top + scrollY port-side; the bg literal
// VERBATIM regardless.
#[test]
fn dissolve_draw_window_sums_port_side() {
    let mut sc = Scenario::happy();
    sc.scroll = (33.0, 44.0);
    let log = RefCell::new(Vec::<String>::new());
    run(&sc, &log);
    assert!(
        log.borrow()
            .contains(&"draw-window:808:133:94:800:600:rgba(0,0,0,0)".to_string()),
        "the sums (100+33 / 50+44) must ride port-side"
    );
}

// CHAIN-WITNESS (the D6 form): the bind_parameters seam wired to the
// REAL bind_parameters (Q0635 — the same-batch port). Proves: the
// element handle (505) FLOWS through the seam; the rect is RE-READ
// (the SECOND element-rect:505 leg — the ports NEVER share a rect —
// the 3x2 bind rect differs from the 800x600 dissolve rect); the 8
// uniforms + buffer legs ride IN ORDER; dissolve CONTINUES AFTER the
// bind legs (set-animation-start-time + request-animation-frame).
#[test]
fn dissolve_chain_witness_real_bind_parameters() {
    let log = RefCell::new(Vec::<String>::new());
    run_dissolve(
        Some(505),
        true,
        false,
        1920,
        1080,
        1024,
        768,
        Some(202),
        10.0,
        20.0,
        |el| {
            log.borrow_mut().push(format!("element-rect:{el}"));
            (100.0, 50.0, 800.0, 600.0)
        },
        |msg| log.borrow_mut().push(format!("console-warn:{msg}")),
        |tag| {
            log.borrow_mut().push(format!("create-element:{tag}"));
            707
        },
        |c, w| log.borrow_mut().push(format!("set-width:{c}:{w}")),
        |c, h| log.borrow_mut().push(format!("set-height:{c}:{h}")),
        |cv| {
            log.borrow_mut().push(format!("get-context-2d:{cv}"));
            808
        },
        |id| {
            log.borrow_mut()
                .push(format!("root-get-element-by-id:{id}"));
            Some(101)
        },
        |ctx, x, y, w, h, bg| {
            log.borrow_mut()
                .push(format!("draw-window:{ctx}:{x}:{y}:{w}:{h}:{bg}"))
        },
        |cv| log.borrow_mut().push(format!("load-texture:{cv}")),
        |el| {
            // The REAL Q0635 port — its OWN witness legs ride the
            // SAME log; its OWN rect read (3x2 — the second read).
            let _: (u64, u64) = bind_parameters(
                el,
                202,
                2.5,
                1920.0,
                1080.0,
                303,
                Some(808),
                |e| {
                    log.borrow_mut().push(format!("element-rect:{e}"));
                    (100.0, 50.0, 3.0, 2.0)
                },
                |gl, pr| log.borrow_mut().push(format!("use-program:{gl}:{pr}")),
                |name| {
                    log.borrow_mut()
                        .push(format!("get-uniform-location:{name}"));
                    UniformLocation
                },
                |_, value| log.borrow_mut().push(format!("uniform-1f:{value}")),
                |gl, buf| log.borrow_mut().push(format!("delete-buffer:{gl}:{buf}")),
                |gl| {
                    log.borrow_mut().push(format!("create-buffer:{gl}"));
                    909
                },
                |gl, buf| {
                    log.borrow_mut()
                        .push(format!("bind-array-buffer:{gl}:{buf}"))
                },
                |gl, indices| {
                    log.borrow_mut().push(format!(
                        "buffer-data:{gl}:[{}]",
                        indices
                            .iter()
                            .map(|v| v.to_string())
                            .collect::<Vec<_>>()
                            .join(",")
                    ))
                },
                |gl, pr, name| {
                    log.borrow_mut()
                        .push(format!("get-attrib-location:{gl}:{pr}:{name}"));
                    7
                },
                |gl, loc| {
                    log.borrow_mut()
                        .push(format!("enable-vertex-attrib-array:{gl}:{loc}"))
                },
                |gl, loc, size, norm, stride, offset| {
                    log.borrow_mut().push(format!(
                        "vertex-attrib-pointer:{gl}:{loc}:{size}:{norm}:{stride}:{offset}"
                    ))
                },
            );
        },
        || log.borrow_mut().push("set-has-triggered".to_string()),
        || log.borrow_mut().push("set-on-complete".to_string()),
        |gl, a, b, c, d| {
            log.borrow_mut()
                .push(format!("viewport:{gl}:{a}:{b}:{c}:{d}"))
        },
        |t| {
            log.borrow_mut()
                .push(format!("set-animation-start-time:{t}"))
        },
        |_| {},
        |_| {
            log.borrow_mut().push("request-animation-frame".to_string());
            55
        },
    );
    let legs = log.borrow();
    let tail_start = legs
        .iter()
        .position(|l| l.starts_with("draw-window:"))
        .expect("the draw-window leg must exist")
        + 1;
    assert_eq!(
        &legs[tail_start..],
        &[
            // the JS order: draw → loadTexture → bindParameters.
            "load-texture:707",
            // bind's OWN rect read — the SECOND element-rect:505 leg
            // (the rect is NOT shared — the 3x2 bind rect differs).
            "element-rect:505",
            "use-program:202:303",
            "get-uniform-location:u_AnimationDuration",
            "uniform-1f:2.5",
            "get-uniform-location:u_ParticleSize",
            "uniform-1f:1",
            "get-uniform-location:u_ViewportWidth",
            "uniform-1f:1920",
            "get-uniform-location:u_ViewportHeight",
            "uniform-1f:1080",
            "get-uniform-location:u_TextureWidth",
            "uniform-1f:3",
            "get-uniform-location:u_TextureHeight",
            "uniform-1f:2",
            "get-uniform-location:u_TextureLeft",
            "uniform-1f:100",
            "get-uniform-location:u_TextureTop",
            "uniform-1f:50",
            "delete-buffer:202:808",
            "create-buffer:202",
            "bind-array-buffer:202:909",
            "buffer-data:202:[0,1,2,3,4,5]",
            "get-attrib-location:202:303:a_ParticleIndex",
            "enable-vertex-attrib-array:202:7",
            "vertex-attrib-pointer:202:7:1:false:0:0",
            // dissolve CONTINUES after the bind legs.
            "set-animation-start-time:-1",
            "request-animation-frame",
        ],
        "the bind legs must ride IN ORDER between draw-window and the tail"
    );
}

// D10: purity — identical input twice (fresh state per run) →
// identical legs; ×1000 runs (the convention).
#[test]
fn dissolve_purity_1000_calls() {
    let first = RefCell::new(Vec::<String>::new());
    run(&Scenario::happy(), &first);
    let expected = first.into_inner();
    for _ in 0..1000 {
        let log = RefCell::new(Vec::<String>::new());
        run(&Scenario::happy(), &log);
        assert_eq!(*log.borrow(), expected, "purity violated");
    }
}
