// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `bind_parameters` —
// `src/zen/boosts/ZenZapDissolve.sys.mjs:394` (Q0635 — size 43,
// SYNC). Pins from probe b274_probe.js B1–B5 (Node v24
// host-language reimplementation; NOT original-code runs). Handles:
// element=505, gl=202, program=303, buffer=909, existing=808,
// aLoc=7.
use rewritten_rust::zen::boosts::zap_dissolve::{bind_parameters, UniformLocation};
use std::cell::RefCell;

#[allow(clippy::too_many_arguments)]
fn run_bind_parameters(
    element: u64,
    gl: u64,
    duration: f64,
    inner_width: f64,
    inner_height: f64,
    program: u64,
    existing_buffer: Option<u64>,
    element_rect: impl FnOnce(u64) -> (f64, f64, f64, f64),
    use_program: impl FnOnce(u64, u64),
    get_uniform_location: impl FnMut(&str) -> UniformLocation,
    uniform_1f: impl FnMut(UniformLocation, f64),
    delete_buffer: impl FnOnce(u64, u64),
    create_buffer: impl FnOnce(u64) -> u64,
    bind_array_buffer: impl FnOnce(u64, u64),
    buffer_data: impl FnOnce(u64, &[f64]),
    get_attrib_location: impl FnOnce(u64, u64, &str) -> i32,
    enable_vertex_attrib_array: impl FnOnce(u64, i32),
    vertex_attrib_pointer: impl FnOnce(u64, i32, i32, bool, u64, u64),
) -> (u64, u64) {
    bind_parameters(
        element,
        gl,
        duration,
        inner_width,
        inner_height,
        program,
        existing_buffer,
        element_rect,
        use_program,
        get_uniform_location,
        uniform_1f,
        delete_buffer,
        create_buffer,
        bind_array_buffer,
        buffer_data,
        get_attrib_location,
        enable_vertex_attrib_array,
        vertex_attrib_pointer,
    )
}

// The standard scenario: the witness closures ride the SAME log.
struct BindScenario {
    rect: (f64, f64, f64, f64),
    existing_buffer: Option<u64>,
}

impl BindScenario {
    fn happy() -> Self {
        BindScenario {
            rect: (100.0, 50.0, 3.0, 2.0),
            existing_buffer: Some(808),
        }
    }
}

fn run_bind(sc: &BindScenario, log: &RefCell<Vec<String>>) -> (u64, u64) {
    run_bind_parameters(
        505,
        202,
        2.5,
        1920.0,
        1080.0,
        303,
        sc.existing_buffer,
        |e| {
            log.borrow_mut().push(format!("element-rect:{e}"));
            sc.rect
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
    )
}

// B1: the happy grid — 3x2 → cols=3 rows=2 → 6 particles; the
// written pair (6, 909); the rect read is the FIRST leg (its OWN
// read — the head); the full leg sequence.
#[test]
fn bind_happy_grid_and_written_pair() {
    let log = RefCell::new(Vec::<String>::new());
    let pair = run_bind(&BindScenario::happy(), &log);
    assert_eq!(pair, (6, 909), "the written pair (particles, buffer)");
    assert_eq!(
        *log.borrow(),
        vec![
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
        ]
    );
}

// B1-uniforms: the EIGHT setUniform1f calls — names VERBATIM in
// source order; the values (duration / particleSize=1 / innerW /
// innerH / rect.width / rect.height / rect.left / rect.top).
#[test]
fn bind_uniform_sequence_verbatim() {
    let log = RefCell::new(Vec::<String>::new());
    run_bind(&BindScenario::happy(), &log);
    let legs = log.borrow();
    let uniforms: Vec<&str> = legs
        .iter()
        .filter(|l| l.starts_with("get-uniform-location:"))
        .map(|l| l.trim_start_matches("get-uniform-location:"))
        .collect();
    assert_eq!(
        uniforms,
        vec![
            "u_AnimationDuration",
            "u_ParticleSize",
            "u_ViewportWidth",
            "u_ViewportHeight",
            "u_TextureWidth",
            "u_TextureHeight",
            "u_TextureLeft",
            "u_TextureTop",
        ],
        "the 8 uniform names VERBATIM in source order"
    );
    let values: Vec<String> = legs
        .iter()
        .filter(|l| l.starts_with("uniform-1f:"))
        .cloned()
        .collect();
    assert_eq!(
        values,
        vec![
            "uniform-1f:2.5",
            "uniform-1f:1",
            "uniform-1f:1920",
            "uniform-1f:1080",
            "uniform-1f:3",
            "uniform-1f:2",
            "uniform-1f:100",
            "uniform-1f:50",
        ],
        "the uniform values in source order"
    );
}

// B2: the CONDITIONAL deleteBuffer — existing Some → the delete leg
// rides BEFORE create-buffer; existing None → NO delete leg.
#[test]
fn bind_existing_buffer_conditional_delete() {
    let log = RefCell::new(Vec::<String>::new());
    run_bind(&BindScenario::happy(), &log);
    let legs = log.borrow();
    let delete_at = legs
        .iter()
        .position(|l| l.starts_with("delete-buffer:"))
        .expect("Some(808) → the delete leg must ride");
    let create_at = legs
        .iter()
        .position(|l| l.starts_with("create-buffer:"))
        .expect("the create leg must exist");
    assert!(delete_at < create_at, "delete BEFORE create");
    assert_eq!(legs[delete_at], "delete-buffer:202:808");

    let mut sc = BindScenario::happy();
    sc.existing_buffer = None;
    let log = RefCell::new(Vec::<String>::new());
    run_bind(&sc, &log);
    assert!(
        !log.borrow().iter().any(|l| l.starts_with("delete-buffer:")),
        "None → NO delete leg"
    );
}

// B3: the FLOOR semantics — 3.7x2.2 → cols=3 rows=2 (floor) → 6
// particles; the written pair (6, 909).
#[test]
fn bind_floor_semantics() {
    let mut sc = BindScenario::happy();
    sc.rect = (100.0, 50.0, 3.7, 2.2);
    let log = RefCell::new(Vec::<String>::new());
    let pair = run_bind(&sc, &log);
    assert_eq!(pair, (6, 909), "floor(3.7)=3 × floor(2.2)=2 = 6");
    assert!(log
        .borrow()
        .contains(&"buffer-data:202:[0,1,2,3,4,5]".to_string()));
}

// B4: zero dimensions → 0 particles → EMPTY indices; the written
// pair (0, 909) — the zero grid is NOT a guard here (dissolve's
// zero-check is UPSTREAM; bind_parameters binds whatever it gets).
#[test]
fn bind_zero_dims_empty_indices() {
    let mut sc = BindScenario::happy();
    sc.rect = (100.0, 50.0, 0.0, 0.0);
    let log = RefCell::new(Vec::<String>::new());
    let pair = run_bind(&sc, &log);
    assert_eq!(pair, (0, 909));
    assert!(
        log.borrow().contains(&"buffer-data:202:[]".to_string()),
        "0 particles → EMPTY indices"
    );
}

// B1b: the indices are the SEQUENTIAL integers 0..particlesCount
// PORT-SIDE (the Float32Array carrier → Vec<f64> — the host
// converts); a larger grid proves the sequence (5x2 → 10).
#[test]
fn bind_indices_sequential_port_side() {
    let mut sc = BindScenario::happy();
    sc.rect = (0.0, 0.0, 5.0, 2.0);
    let log = RefCell::new(Vec::<String>::new());
    let pair = run_bind(&sc, &log);
    assert_eq!(pair, (10, 909));
    let expected: String = (0..10).map(|i| i.to_string()).collect::<Vec<_>>().join(",");
    assert!(
        log.borrow()
            .contains(&format!("buffer-data:202:[{expected}]")),
        "the indices must be 0..count SEQUENTIAL"
    );
}

// B1b-gl: the GL constants ENCAPSULIZED by the seams (ARRAY_BUFFER /
// STATIC_DRAW / FLOAT — NO constant leaks port-side); the
// vertexAttribPointer literals 1/false/0/0 PORT-SIDE.
#[test]
fn bind_gl_constants_encapsulated() {
    let log = RefCell::new(Vec::<String>::new());
    run_bind(&BindScenario::happy(), &log);
    let legs = log.borrow();
    assert!(legs.contains(&"bind-array-buffer:202:909".to_string()));
    assert!(legs.contains(&"buffer-data:202:[0,1,2,3,4,5]".to_string()));
    assert!(
        legs.contains(&"vertex-attrib-pointer:202:7:1:false:0:0".to_string()),
        "the 1/false/0/0 literals ride PORT-SIDE; FLOAT encapsulated"
    );
    assert!(
        !legs.iter().any(|l| l.contains("ARRAY_BUFFER")
            || l.contains("STATIC_DRAW")
            || l.contains("FLOAT")),
        "NO GL constant may leak port-side"
    );
}

// B1b-attrib: the attribute name «a_ParticleIndex» VERBATIM + the
// program handle flows + the aLoc (7) rides enable/pointer.
#[test]
fn bind_attrib_name_and_program_verbatim() {
    let log = RefCell::new(Vec::<String>::new());
    run_bind(&BindScenario::happy(), &log);
    let legs = log.borrow();
    assert!(legs.contains(&"get-attrib-location:202:303:a_ParticleIndex".to_string()));
    assert!(legs.contains(&"enable-vertex-attrib-array:202:7".to_string()));
    assert!(legs.contains(&"use-program:202:303".to_string()));
}

// B5: purity — identical input twice → identical legs + pair; ×1000
// runs (the convention).
#[test]
fn bind_purity_1000_calls() {
    let first_log = RefCell::new(Vec::<String>::new());
    let first_pair = run_bind(&BindScenario::happy(), &first_log);
    let expected_legs = first_log.into_inner();
    for _ in 0..1000 {
        let log = RefCell::new(Vec::<String>::new());
        let pair = run_bind(&BindScenario::happy(), &log);
        assert_eq!(pair, first_pair, "purity violated (pair)");
        assert_eq!(*log.borrow(), expected_legs, "purity violated (legs)");
    }
}
