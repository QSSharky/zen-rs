// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The ZAP-DISSOLVE family wirings — slice 1 of the zap-cluster
//! (ZenZapDissolve.sys.mjs :47-:599 / the port file zap_dissolve.rs —
//! the 22 wire-ports: the GLSL math octet (the Q0623 mix1 + the
//! Q0619/Q0620/Q0621 hash trio + the Q0622 toNDC + the Q0624
//! particlePixelPos + the Q0625 rotate2D + the Q0626
//! animatedPosition); the Q0637 setUniform1f pair + the Q0641
//! getElementById lookup; the Q0632 compileShader + the Q0636
//! requestDraw scheduler; the Q0628 initialize + the Q0629
//! initializeElements + the Q0631 createProgram program chain; the
//! Q0633 getImageData reader + the Q0630 resizeCanvasToClientSize +
//! the Q0638 draw frame loop; the Q0644 resetForNextRun + the Q0645
//! tearDown GL-cleanup twins; the Q0639 dissolve trigger + the Q0635
//! bindParameters particle-binder.
//!
//! The leg conventions (the b102-b111 house style — colon-joined,
//! flattened): the composed ports (the draw/dissolve set_uniform1f +
//! request_draw forwards, the initialize_elements resize +
//! get_element_by_id forwards, the create_program compile_shader
//! double-forward) carry NO internal legs from the composed seams
//! (the in-family composition precedent — the forwarded seams log
//! THEIR OWN legs through the shared closures); the rAF deferred
//! bodies RUN (the wire executes the boxed body with the fixture
//! timestamp RAF_T — the host model); the unit-carrier legs
//! (Shader/UniformLocation) ride the CALL-ORDER counters (the
//! wire fixture labels the otherwise-identical unit calls — the
//! order IS the port behavior: attach_shader:1/2, delete_shader:N);
//! the get_compile_status fixture answers ride a call-order counter
//! (vertex FIRST, fragment SECOND — the port call order).
//!
//! The f64 discipline: the call facts decode through the MARKER
//! convention («nan» / «inf» / «-inf» ride as STRING facts — the
//! boosts_manager f64_from_call sibling); the leg position rides the
//! RUST Display form (render_f64_leg — the «-0» class KEEPS the sign
//! — the JS String(-0) = «0» divergence RECORDED, NOT fixed); the
//! result position rides json_f64 (the integral-float INTEGER
//! lexical form — the animated_position z/w LITERALS ride the RAW
//! f64 form: the trace pins 0.0/1.0 floats — the port-side literals
//! are NOT integral-normalized). The NON-FINITE result class
//! (the Infinity ratios, the NaN poisoning chains) and the THROW
//! classes stay UNTRACEABLE (the trace format carries no
//! NaN/Infinity/panic — the json_f64 precedent; the classes ride
//! the probe self-checks + the docs).
//!
//! The libm host divergence (the RECORD, NOT fixed): the Node probe
//! Math.sin (V8 fdlibm) and the Rust f64::sin (glibc) DIVERGE by
//! 1-2 ulp on SOME inputs (verified bit-exact: glibc == python
//! math.sin on all five trig ports; the divergence is the NODE-side
//! libm). The traces PIN the glibc/Rust values (the artifact side);
//! the witness cell zap_dissolve_hash3_negative_offset rides the
//! recorded delta (the docs carry the class).
//!
//! The slice 2 (the zap-cluster remainder — zap-overlay 12 +
//! zap-bar 6): the NEXT slice after this one (the INTEGRATION-113
//! pointer — the scout decision).

use super::{compare_legs, compare_result, json_f64, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::boosts::zap_dissolve::{
    animated_position, bind_parameters, compile_shader, create_program, dissolve, draw,
    get_element_by_id, get_image_data, hash1, hash2, hash3, initialize, initialize_elements, mix1,
    particle_pixel_pos, request_draw, reset_for_next_run, resize_canvas_to_client_size, rotate2_d,
    set_uniform1f, tear_down, to_ndc, Shader, UniformLocation,
};
use serde_json::{json, Value};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// The rAF fixture timestamp (the wire host model — the deferred
/// body RUNS with this fixed frame time; the witness legs
/// «draw_callback:123» testify the passthrough).
const RAF_T: f64 = 123.0;

// --- the local helpers (the share_dialog siblings — the private
// helpers ride per-file; the duplication is the file-self-contained
// convention) ---

/// The f64 call-fact decoder — the trace carries the number OR the
/// MARKER string («nan» / «inf» / «-inf»; JSON cannot carry the
/// non-finite values; the -0 class cannot ride a JSON call fact
/// (JSON.stringify(-0) = «0») — documented, NOT traced).
fn f64_from_call(v: Value) -> f64 {
    if let Value::String(s) = &v {
        match s.as_str() {
            "nan" => return f64::NAN,
            "inf" => return f64::INFINITY,
            "-inf" => return f64::NEG_INFINITY,
            _ => {}
        }
    }
    serde_json::from_value(v).expect("the trace carries the f64 (number or marker string)")
}

/// The f64 leg rendering — the Rust Display form (integral floats
/// take the INTEGER lexical form; the «-0» class KEEPS the sign —
/// the JS String(-0) = «0» divergence RECORDED, NOT fixed).
fn render_f64_leg(v: f64) -> String {
    format!("{v}")
}

/// The f64-array reader (the rect facts — marker-capable).
fn read_f64_array(v: &Value) -> Vec<f64> {
    v.as_array()
        .expect("the trace carries the f64 array fact")
        .iter()
        .map(|x| f64_from_call(x.clone()))
        .collect()
}

/// The DOMRect 4-tuple reader (left, top, width, height — the
/// convention; the dissolve + bind_parameters rect facts).
fn rect_quad(v: &Value) -> (f64, f64, f64, f64) {
    let arr = read_f64_array(v);
    let left = *arr.first().expect("the rect quad carries the left member");
    let top = *arr.get(1).expect("the rect quad carries the top member");
    let width = *arr.get(2).expect("the rect quad carries the width member");
    let height = *arr.get(3).expect("the rect quad carries the height member");
    (left, top, width, height)
}

/// The null-or-handle reader (the Option<u64> facts — null rides
/// None; the B145 convention).
fn option_u64(v: &Value) -> Option<u64> {
    if v.is_null() {
        None
    } else {
        Some(serde_json::from_value(v.clone()).expect("the trace carries the u64 handle or null"))
    }
}

// --- the GLSL math octet (the Q0623 mix1 + the Q0619/Q0620/Q0621
// hash trio + the Q0622 toNDC + the Q0624 particlePixelPos + the
// Q0625 rotate2D + the Q0626 animatedPosition) — PURE (no legs) ---

/// The Q0623 mix1 wiring — the linear interpolation
/// a + (b - a) * t. Pure (no legs).
pub(in crate::host::equivalence) fn wire_zap_dissolve_mix1(spec: &TraceSpec) -> Verdict {
    let a = f64_from_call(spec.call["a"].clone());
    let b = f64_from_call(spec.call["b"].clone());
    let t = f64_from_call(spec.call["t"].clone());
    let result = mix1(a, b, t);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, json_f64(result)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q0619 hash1 wiring — fract(sin(n) * 100000). Pure (no legs).
/// The libm class: the trace pins the glibc/Rust value (the header
/// RECORD).
pub(in crate::host::equivalence) fn wire_zap_dissolve_hash1(spec: &TraceSpec) -> Verdict {
    let n = f64_from_call(spec.call["n"].clone());
    let result = hash1(n);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, json_f64(result)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q0620 hash2 wiring — fract(sin(dot) * 43758.5453123). Pure
/// (no legs). The libm class rides the header RECORD.
pub(in crate::host::equivalence) fn wire_zap_dissolve_hash2(spec: &TraceSpec) -> Verdict {
    let px = f64_from_call(spec.call["px"].clone());
    let py = f64_from_call(spec.call["py"].clone());
    let result = hash2(px, py);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, json_f64(result)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q0621 hash3 wiring — the offset-shifted dot vector
/// (px * (12.9898 + offset) + py * (78.233 - offset)). Pure (no
/// legs). The libm class rides the header RECORD (the
/// hash3_negative_offset cell is the witness).
pub(in crate::host::equivalence) fn wire_zap_dissolve_hash3(spec: &TraceSpec) -> Verdict {
    let px = f64_from_call(spec.call["px"].clone());
    let py = f64_from_call(spec.call["py"].clone());
    let offset = f64_from_call(spec.call["offset"].clone());
    let result = hash3(px, py, offset);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, json_f64(result)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q0622 toNDC wiring — the pixel-to-NDC coords (the Y-axis
/// flip). Pure (no legs). The ZERO-viewport class (the Infinity
/// ratios) stays UNTRACEABLE (the probe self-check witnesses it).
pub(in crate::host::equivalence) fn wire_zap_dissolve_to_ndc(spec: &TraceSpec) -> Verdict {
    let px = f64_from_call(spec.call["px"].clone());
    let py = f64_from_call(spec.call["py"].clone());
    let viewport_width = f64_from_call(spec.call["viewport_width"].clone());
    let viewport_height = f64_from_call(spec.call["viewport_height"].clone());
    let v = to_ndc(px, py, viewport_width, viewport_height);
    let rendered = json!({"x": json_f64(v.x), "y": json_f64(v.y)});
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, rendered),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q0624 particlePixelPos wiring — the grid layout (the cols
/// clamp: cols < 1 rides 1). Pure (no legs).
pub(in crate::host::equivalence) fn wire_zap_dissolve_particle_pixel_pos(
    spec: &TraceSpec,
) -> Verdict {
    let index = f64_from_call(spec.call["index"].clone());
    let texture_width = f64_from_call(spec.call["texture_width"].clone());
    let particle_size = f64_from_call(spec.call["particle_size"].clone());
    let texture_left = f64_from_call(spec.call["texture_left"].clone());
    let texture_top = f64_from_call(spec.call["texture_top"].clone());
    let v = particle_pixel_pos(
        index,
        texture_width,
        particle_size,
        texture_left,
        texture_top,
    );
    let rendered = json!({"x": json_f64(v.x), "y": json_f64(v.y)});
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, rendered),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q0625 rotate2D wiring — the column-major mat2(c, -s, s, c).
/// Pure (no legs). The «-0» class at angle 0: the RESULT position
/// converges to 0 (json_f64 — the JS JSON.stringify(-0) = «0»); the
/// LEG position would keep the sign (the render_f64_leg class —
/// RECORDED, NOT fixed; the pin P2b rides docs). The INFINITY angle
/// class (sin/cos Inf = NaN) stays UNTRACEABLE (the probe
/// self-check witnesses it).
pub(in crate::host::equivalence) fn wire_zap_dissolve_rotate2_d(spec: &TraceSpec) -> Verdict {
    let angle = f64_from_call(spec.call["angle"].clone());
    let m = rotate2_d(angle);
    let rendered = json!({
        "m00": json_f64(m.m00),
        "m01": json_f64(m.m01),
        "m10": json_f64(m.m10),
        "m11": json_f64(m.m11),
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, rendered),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q0626 animatedPosition wiring — the toNDC + rotate2D + mix1
/// composition (the vec4 return). Pure (no legs). The z/w LITERALS
/// ride the RAW f64 form (the trace pins 0.0/1.0 floats — the
/// port-side literals are NOT integral-normalized); the x/y members
/// ride json_f64. The ZERO-viewport class (the non-finite poisoning
/// chain) stays UNTRACEABLE (the probe self-check witnesses it).
pub(in crate::host::equivalence) fn wire_zap_dissolve_animated_position(
    spec: &TraceSpec,
) -> Verdict {
    let px = f64_from_call(spec.call["px"].clone());
    let py = f64_from_call(spec.call["py"].clone());
    let seed = f64_from_call(spec.call["seed"].clone());
    let seed2 = f64_from_call(spec.call["seed2"].clone());
    let seed3 = f64_from_call(spec.call["seed3"].clone());
    let t = f64_from_call(spec.call["t"].clone());
    let viewport_width = f64_from_call(spec.call["viewport_width"].clone());
    let viewport_height = f64_from_call(spec.call["viewport_height"].clone());
    let v = animated_position(
        px,
        py,
        seed,
        seed2,
        seed3,
        t,
        viewport_width,
        viewport_height,
    );
    let rendered = json!({
        "x": json_f64(v.x),
        "y": json_f64(v.y),
        "z": Value::from(v.z),
        "w": Value::from(v.w),
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, rendered),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

// --- the Q0637 setUniform1f pair + the Q0641 getElementById
// lookup ---

/// The Q0637 setUniform1f wiring — the getUniformLocation +
/// uniform1f pair. The unit UniformLocation carrier rides the
/// NAME leg (the location is opaque — the name IS the observable).
pub(in crate::host::equivalence) fn wire_zap_dissolve_set_uniform1f(spec: &TraceSpec) -> Verdict {
    let name: String = serde_json::from_value(spec.call["name"].clone())
        .expect("the set_uniform1f trace carries the name fact");
    let value = f64_from_call(spec.call["value"].clone());
    let legs = RefCell::new(Vec::<String>::new());
    set_uniform1f(
        &name,
        value,
        {
            let legs = &legs;
            move |n: &str| {
                legs.borrow_mut().push(format!("get_uniform_location:{n}"));
                UniformLocation
            }
        },
        {
            let legs = &legs;
            move |_loc: UniformLocation, v: f64| {
                legs.borrow_mut()
                    .push(format!("uniform_1f:{}", render_f64_leg(v)));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0641 getElementById wiring — the content-root element
/// lookup. The answer fixture rides the result (number|null).
pub(in crate::host::equivalence) fn wire_zap_dissolve_get_element_by_id(
    spec: &TraceSpec,
) -> Verdict {
    let id: String = serde_json::from_value(spec.call["id"].clone())
        .expect("the get_element_by_id trace carries the id fact");
    let answer = option_u64(&spec.call["answer"]);
    let legs = RefCell::new(Vec::<String>::new());
    let result = get_element_by_id(&id, {
        let legs = &legs;
        move |i: &str| {
            legs.borrow_mut()
                .push(format!("root_get_element_by_id:{i}"));
            answer
        }
    });
    let rendered = match result {
        Some(h) => Value::from(h),
        None => Value::Null,
    };
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, rendered),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- the Q0632 compileShader + the Q0636 requestDraw scheduler
// ---

/// The Q0632 compileShader wiring — create + source + compile + the
/// status check; the failure path: the info-log read + the console
/// error + the delete. The unit Shader carrier rides the plain legs
/// (the standalone port — the create_program context carries the
/// call-order counters). The result: «shader»|null.
pub(in crate::host::equivalence) fn wire_zap_dissolve_compile_shader(spec: &TraceSpec) -> Verdict {
    let source: String = serde_json::from_value(spec.call["source"].clone())
        .expect("the compile_shader trace carries the source fact");
    let shader_type: u32 = serde_json::from_value(spec.call["shader_type"].clone())
        .expect("the compile_shader trace carries the shader_type fact");
    let compile_status: bool = serde_json::from_value(spec.call["compile_status"].clone())
        .expect("the compile_shader trace carries the compile_status fact");
    let info_log: String = serde_json::from_value(spec.call["info_log"].clone())
        .expect("the compile_shader trace carries the info_log fact");
    let legs = RefCell::new(Vec::<String>::new());
    let result = compile_shader(
        &source,
        shader_type,
        {
            let legs = &legs;
            move |t: u32| {
                legs.borrow_mut().push(format!("create_shader:{t}"));
                Shader
            }
        },
        {
            let legs = &legs;
            move |_s: Shader, src: &str| {
                legs.borrow_mut().push(format!("shader_source:{src}"));
            }
        },
        {
            let legs = &legs;
            move |_s: Shader| {
                legs.borrow_mut().push("compile".to_string());
            }
        },
        {
            let legs = &legs;
            move |_s: Shader| {
                legs.borrow_mut().push("get_compile_status".to_string());
                compile_status
            }
        },
        {
            let legs = &legs;
            move |_s: Shader| {
                legs.borrow_mut().push("get_info_log".to_string());
                info_log.clone()
            }
        },
        {
            let legs = &legs;
            move |_s: Shader| {
                legs.borrow_mut().push("delete_shader".to_string());
            }
        },
        {
            let legs = &legs;
            move |m: &str, l: &str| {
                legs.borrow_mut().push(format!("console_error:{m}:{l}"));
            }
        },
    );
    let rendered = match result {
        Some(_) => Value::String("shader".to_string()),
        None => Value::Null,
    };
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, rendered),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0636 requestDraw wiring — the animation-frame scheduler.
/// The rAF closure LOGS the schedule leg and RUNS the boxed body
/// with the fixture timestamp (the host model); the draw_callback
/// leg testifies the passthrough. The result: the rAF handle
/// (the written-state shape — the B251 convention).
pub(in crate::host::equivalence) fn wire_zap_dissolve_request_draw(spec: &TraceSpec) -> Verdict {
    let handle: u64 = serde_json::from_value(spec.call["handle"].clone())
        .expect("the request_draw trace carries the handle fact");
    let legs_rc: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let result = request_draw(
        {
            let legs = legs_rc.clone();
            move |t: f64| {
                legs.borrow_mut()
                    .push(format!("draw_callback:{}", render_f64_leg(t)));
            }
        },
        {
            let legs = legs_rc.clone();
            move |boxed: Box<dyn FnOnce(f64) + 'static>| -> u64 {
                legs.borrow_mut()
                    .push("request_animation_frame".to_string());
                boxed(RAF_T);
                handle
            }
        },
    );
    let observed = legs_rc.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- the Q0628 initialize ---

/// The Q0628 initialize wiring — the silent-guard insert + append +
/// elements + the flag write. The guard cell: ZERO legs (the twin
/// divergence from Q0574 — no warn leg). The result: the content
/// handle|null (the written-state shape — the B257 convention).
pub(in crate::host::equivalence) fn wire_zap_dissolve_initialize(spec: &TraceSpec) -> Verdict {
    let initialized: bool = serde_json::from_value(spec.call["initialized"].clone())
        .expect("the initialize trace carries the initialized flag");
    let doc: u64 = serde_json::from_value(spec.call["doc"].clone())
        .expect("the initialize trace carries the doc handle");
    let fragment: u64 = serde_json::from_value(spec.call["fragment"].clone())
        .expect("the initialize trace carries the fragment handle");
    let content_handle: u64 = serde_json::from_value(spec.call["content_handle"].clone())
        .expect("the initialize trace carries the content handle");
    let legs = RefCell::new(Vec::<String>::new());
    let result = initialize(
        initialized,
        doc,
        fragment,
        {
            let legs = &legs;
            move |d: u64| {
                legs.borrow_mut()
                    .push(format!("insert_anonymous_content:{d}"));
                content_handle
            }
        },
        {
            let legs = &legs;
            move |p: u64, c: u64| {
                legs.borrow_mut().push(format!("append_child:{p}:{c}"));
            }
        },
        {
            let legs = &legs;
            move || {
                legs.borrow_mut().push("initialize_elements".to_string());
            }
        },
        {
            let legs = &legs;
            move || {
                legs.borrow_mut().push("mark_initialized".to_string());
            }
        },
    );
    let rendered = match result {
        Some(h) => Value::from(h),
        None => Value::Null,
    };
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, rendered),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- the Q0633 getImageData reader ---

/// The Q0633 getImageData wiring — the particle-image canvas chain
/// (the id leg + the ownerDocument hop + the createElement + the
/// dimension writes + the 2d context + the drawImage + the
/// getImageData read). The handles ride the fixture facts; the
/// NULL-element THROW class stays UNTRACEABLE (the expect documents
/// the contract — the probe self-check witnesses it).
pub(in crate::host::equivalence) fn wire_zap_dissolve_get_image_data(spec: &TraceSpec) -> Verdict {
    let image: u64 = serde_json::from_value(spec.call["image"].clone())
        .expect("the get_image_data trace carries the image handle");
    let image_width: u64 = serde_json::from_value(spec.call["image_width"].clone())
        .expect("the get_image_data trace carries the image_width fact");
    let image_height: u64 = serde_json::from_value(spec.call["image_height"].clone())
        .expect("the get_image_data trace carries the image_height fact");
    let canvas_element: u64 = serde_json::from_value(spec.call["canvas_element"].clone())
        .expect("the get_image_data trace carries the canvas_element handle");
    let owner_doc: u64 = serde_json::from_value(spec.call["owner_doc"].clone())
        .expect("the get_image_data trace carries the owner_doc handle");
    let created_canvas: u64 = serde_json::from_value(spec.call["created_canvas"].clone())
        .expect("the get_image_data trace carries the created_canvas handle");
    let context: u64 = serde_json::from_value(spec.call["context"].clone())
        .expect("the get_image_data trace carries the context handle");
    let image_data: u64 = serde_json::from_value(spec.call["image_data"].clone())
        .expect("the get_image_data trace carries the image_data handle");
    let legs = RefCell::new(Vec::<String>::new());
    let result = get_image_data(
        image,
        image_width,
        image_height,
        {
            let legs = &legs;
            move |i: &str| {
                legs.borrow_mut()
                    .push(format!("root_get_element_by_id:{i}"));
                Some(canvas_element)
            }
        },
        {
            let legs = &legs;
            move |e: u64| {
                legs.borrow_mut().push(format!("owner_document:{e}"));
                owner_doc
            }
        },
        {
            let legs = &legs;
            move |d: u64, tag: &str| {
                legs.borrow_mut().push(format!("create_element:{d}:{tag}"));
                created_canvas
            }
        },
        {
            let legs = &legs;
            move |c: u64, w: u64| {
                legs.borrow_mut().push(format!("set_width:{c}:{w}"));
            }
        },
        {
            let legs = &legs;
            move |c: u64, h: u64| {
                legs.borrow_mut().push(format!("set_height:{c}:{h}"));
            }
        },
        {
            let legs = &legs;
            move |c: u64, ctx: &str| {
                legs.borrow_mut().push(format!("get_context_2d:{c}:{ctx}"));
                context
            }
        },
        {
            let legs = &legs;
            move |ctx: u64, img: u64, x: f64, y: f64| {
                legs.borrow_mut().push(format!(
                    "draw_image:{ctx}:{img}:{}:{}",
                    render_f64_leg(x),
                    render_f64_leg(y)
                ));
            }
        },
        {
            let legs = &legs;
            move |ctx: u64, x: f64, y: f64, w: u64, h: u64| {
                legs.borrow_mut().push(format!(
                    "get_image_data:{ctx}:{}:{}:{w}:{h}",
                    render_f64_leg(x),
                    render_f64_leg(y)
                ));
                image_data
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- the Q0630 resizeCanvasToClientSize ---

/// The Q0630 resizeCanvasToClientSize wiring — the strict-!==
/// disjunction + the TWO writes + the CONDITIONAL viewport leg (the
/// webgl truthiness). The match case: the SILENT no-op.
pub(in crate::host::equivalence) fn wire_zap_dissolve_resize_canvas_to_client_size(
    spec: &TraceSpec,
) -> Verdict {
    let canvas: u64 = serde_json::from_value(spec.call["canvas"].clone())
        .expect("the resize_canvas_to_client_size trace carries the canvas handle");
    let inner_width: u64 = serde_json::from_value(spec.call["inner_width"].clone())
        .expect("the resize_canvas_to_client_size trace carries the inner_width fact");
    let inner_height: u64 = serde_json::from_value(spec.call["inner_height"].clone())
        .expect("the resize_canvas_to_client_size trace carries the inner_height fact");
    let canvas_width: u64 = serde_json::from_value(spec.call["canvas_width"].clone())
        .expect("the resize_canvas_to_client_size trace carries the canvas_width fact");
    let canvas_height: u64 = serde_json::from_value(spec.call["canvas_height"].clone())
        .expect("the resize_canvas_to_client_size trace carries the canvas_height fact");
    let webgl = option_u64(&spec.call["webgl"]);
    let legs = RefCell::new(Vec::<String>::new());
    resize_canvas_to_client_size(
        canvas,
        inner_width,
        inner_height,
        canvas_width,
        canvas_height,
        webgl,
        {
            let legs = &legs;
            move |c: u64, w: u64| {
                legs.borrow_mut().push(format!("set_width:{c}:{w}"));
            }
        },
        {
            let legs = &legs;
            move |c: u64, h: u64| {
                legs.borrow_mut().push(format!("set_height:{c}:{h}"));
            }
        },
        {
            let legs = &legs;
            move |g: u64, x: u64, y: u64, w: u64, h: u64| {
                legs.borrow_mut()
                    .push(format!("viewport:{g}:{x}:{y}:{w}:{h}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- the Q0638 draw frame loop ---

/// The Q0638 draw wiring — the WebGL frame loop: useProgram FIRST +
/// the STRICT === -1 guard (the read-after-write quirk — the first
/// frame elapsed is ALWAYS 0) + the elapsed arithmetic + the
/// duration guard (elapsed > duration — the reset_for_next_run
/// forward + the EARLY return) + the clear/uniform/drawArrays tail +
/// the request_draw forward (the rAF host model — the boxed body
/// RUNS). The rAF handle is DISCARDED (the port discards — the JS
/// discards too; the seam rides 0 — the unobserved return). The
/// NaN-elapsed class: the duration guard is FALSE → the tail legs
/// run (the uniform_1f:NaN leg is traceable through the marker).
pub(in crate::host::equivalence) fn wire_zap_dissolve_draw(spec: &TraceSpec) -> Verdict {
    let gl: u64 = serde_json::from_value(spec.call["gl"].clone())
        .expect("the draw trace carries the gl handle");
    let program: u64 = serde_json::from_value(spec.call["program"].clone())
        .expect("the draw trace carries the program handle");
    let animation_start_time = f64_from_call(spec.call["animation_start_time"].clone());
    let time = f64_from_call(spec.call["time"].clone());
    let duration = f64_from_call(spec.call["duration"].clone());
    let particles_count: u32 = serde_json::from_value(spec.call["particles_count"].clone())
        .expect("the draw trace carries the particles_count fact");
    let legs_rc: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    draw(
        gl,
        program,
        animation_start_time,
        time,
        duration,
        particles_count,
        {
            let legs = legs_rc.clone();
            move |g: u64, p: u64| {
                legs.borrow_mut().push(format!("use_program:{g}:{p}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move |g: u64| {
                legs.borrow_mut().push(format!("clear:{g}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move |v: f64| {
                legs.borrow_mut()
                    .push(format!("set_animation_start_time:{}", render_f64_leg(v)));
            }
        },
        {
            let legs = legs_rc.clone();
            move || {
                legs.borrow_mut().push("reset_for_next_run".to_string());
            }
        },
        {
            let legs = legs_rc.clone();
            move |n: &str| {
                legs.borrow_mut().push(format!("get_uniform_location:{n}"));
                UniformLocation
            }
        },
        {
            let legs = legs_rc.clone();
            move |_loc: UniformLocation, v: f64| {
                legs.borrow_mut()
                    .push(format!("uniform_1f:{}", render_f64_leg(v)));
            }
        },
        {
            let legs = legs_rc.clone();
            move |g: u64, mode: u32, count: u32| {
                legs.borrow_mut()
                    .push(format!("draw_arrays:{g}:{mode}:{count}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move |t: f64| {
                legs.borrow_mut()
                    .push(format!("draw_callback:{}", render_f64_leg(t)));
            }
        },
        {
            let legs = legs_rc.clone();
            move |boxed: Box<dyn FnOnce(f64) + 'static>| -> u64 {
                legs.borrow_mut()
                    .push("request_animation_frame".to_string());
                boxed(RAF_T);
                0
            }
        },
    );
    let observed = legs_rc.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- the Q0644 resetForNextRun + the Q0645 tearDown GL-cleanup
// twins ---

/// The Q0644 resetForNextRun wiring — the GL-cleanup twin (the
/// texture/buffer delete+null pairs + the clear + the flag writes +
/// the guarded rAF cancel + the guarded onComplete call). The
/// webgl-truthiness guard: the GL block SKIPS, the tail legs still
/// run.
pub(in crate::host::equivalence) fn wire_zap_dissolve_reset_for_next_run(
    spec: &TraceSpec,
) -> Verdict {
    let webgl = option_u64(&spec.call["webgl"]);
    let texture = option_u64(&spec.call["texture"]);
    let buffer = option_u64(&spec.call["buffer"]);
    let raf_id = option_u64(&spec.call["raf_id"]);
    let on_complete = option_u64(&spec.call["on_complete"]);
    let legs = RefCell::new(Vec::<String>::new());
    reset_for_next_run(
        webgl,
        texture,
        buffer,
        raf_id,
        on_complete,
        {
            let legs = &legs;
            move |g: u64, t: u64| {
                legs.borrow_mut().push(format!("delete_texture:{g}:{t}"));
            }
        },
        {
            let legs = &legs;
            move || {
                legs.borrow_mut().push("set_texture_null".to_string());
            }
        },
        {
            let legs = &legs;
            move |g: u64, b: u64| {
                legs.borrow_mut().push(format!("delete_buffer:{g}:{b}"));
            }
        },
        {
            let legs = &legs;
            move || {
                legs.borrow_mut().push("set_buffer_null".to_string());
            }
        },
        {
            let legs = &legs;
            move |g: u64| {
                legs.borrow_mut().push(format!("clear:{g}"));
            }
        },
        {
            let legs = &legs;
            move |v: bool| {
                legs.borrow_mut().push(format!("set_has_triggered:{v}"));
            }
        },
        {
            let legs = &legs;
            move |v: f64| {
                legs.borrow_mut()
                    .push(format!("set_animation_start_time:{}", render_f64_leg(v)));
            }
        },
        {
            let legs = &legs;
            move |id: u64| {
                legs.borrow_mut()
                    .push(format!("cancel_animation_frame:{id}"));
            }
        },
        {
            let legs = &legs;
            move || {
                legs.borrow_mut().push("set_raf_id_null".to_string());
            }
        },
        {
            let legs = &legs;
            move || {
                legs.borrow_mut().push("call_on_complete".to_string());
            }
        },
        {
            let legs = &legs;
            move || {
                legs.borrow_mut().push("set_on_complete_null".to_string());
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0645 tearDown wiring — the GL-cleanup twin with the
/// DIVERGENCE witnesses: NO clear leg; the program delete + the
/// getExtension/loseContext legs; the LOOSE window guard with the
/// #rafId riding AS-IS (null allowed); the UNCONDITIONAL #rafId null
/// write; the content try/catch with the EMPTY catch (the Err rides
/// AS DATA — swallowed SILENTLY, the tail legs still run); the
/// trailing unconditional #content null + #initialized false writes.
pub(in crate::host::equivalence) fn wire_zap_dissolve_tear_down(spec: &TraceSpec) -> Verdict {
    let webgl = option_u64(&spec.call["webgl"]);
    let texture = option_u64(&spec.call["texture"]);
    let buffer = option_u64(&spec.call["buffer"]);
    let program = option_u64(&spec.call["program"]);
    let window = option_u64(&spec.call["window"]);
    let raf_id = option_u64(&spec.call["raf_id"]);
    let content = option_u64(&spec.call["content"]);
    let doc: u64 = serde_json::from_value(spec.call["doc"].clone())
        .expect("the tear_down trace carries the doc handle");
    let lose_ctx = option_u64(&spec.call["lose_ctx"]);
    let remove_throws: bool = match spec.call.get("remove_throws") {
        Some(v) => serde_json::from_value(v.clone())
            .expect("the tear_down trace carries the remove_throws flag"),
        None => false,
    };
    let legs = RefCell::new(Vec::<String>::new());
    tear_down(
        webgl,
        texture,
        buffer,
        program,
        window,
        raf_id,
        content,
        doc,
        {
            let legs = &legs;
            move |g: u64, t: u64| {
                legs.borrow_mut().push(format!("delete_texture:{g}:{t}"));
            }
        },
        {
            let legs = &legs;
            move || {
                legs.borrow_mut().push("set_texture_null".to_string());
            }
        },
        {
            let legs = &legs;
            move |g: u64, b: u64| {
                legs.borrow_mut().push(format!("delete_buffer:{g}:{b}"));
            }
        },
        {
            let legs = &legs;
            move || {
                legs.borrow_mut().push("set_buffer_null".to_string());
            }
        },
        {
            let legs = &legs;
            move |g: u64, p: u64| {
                legs.borrow_mut().push(format!("delete_program:{g}:{p}"));
            }
        },
        {
            let legs = &legs;
            move || {
                legs.borrow_mut().push("set_program_null".to_string());
            }
        },
        {
            let legs = &legs;
            move |g: u64, ext: &str| {
                legs.borrow_mut().push(format!("get_extension:{g}:{ext}"));
                lose_ctx
            }
        },
        {
            let legs = &legs;
            move |h: u64| {
                legs.borrow_mut().push(format!("lose_context:{h}"));
            }
        },
        {
            let legs = &legs;
            move |w: u64, id: Option<u64>| {
                let id_form = match id {
                    Some(h) => h.to_string(),
                    None => "null".to_string(),
                };
                legs.borrow_mut()
                    .push(format!("cancel_animation_frame:{w}:{id_form}"));
            }
        },
        {
            let legs = &legs;
            move || {
                legs.borrow_mut().push("set_raf_id_null".to_string());
            }
        },
        {
            let legs = &legs;
            move |d: u64, c: u64| {
                legs.borrow_mut()
                    .push(format!("remove_anonymous_content:{d}:{c}"));
                if remove_throws {
                    Err(
                        "the removal throws — the empty catch swallows (the JS contract)"
                            .to_string(),
                    )
                } else {
                    Ok(())
                }
            }
        },
        {
            let legs = &legs;
            move || {
                legs.borrow_mut().push("set_content_null".to_string());
            }
        },
        {
            let legs = &legs;
            move |v: bool| {
                legs.borrow_mut().push(format!("set_initialized:{v}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- the Q0629 initializeElements + the Q0631 createProgram
// program chain ---

/// The Q0629 initializeElements wiring — the webgl context + the GL
/// config + the program. The options literal rides the Vec-pairs
/// carrier (the wire formats the pairs — the port passes them
/// VERBATIM); the #webglContext write rides BEFORE the guard (the
/// null result is WRITTEN TOO); the resize forward + the post-resize
/// dimension reads (the CLOSURE seams — an eager pre-read would be
/// STALE on the mismatch path); the createProgram await leg
/// host-resolved; the #program write UNCONDITIONAL (the null result
/// rides). The NULL-element THROW class stays UNTRACEABLE (the
/// expect documents the contract).
pub(in crate::host::equivalence) fn wire_zap_dissolve_initialize_elements(
    spec: &TraceSpec,
) -> Verdict {
    let canvas: u64 = serde_json::from_value(spec.call["canvas"].clone())
        .expect("the initialize_elements trace carries the canvas handle");
    let gl = option_u64(&spec.call["gl"]);
    let inner_width: u64 = serde_json::from_value(spec.call["inner_width"].clone())
        .expect("the initialize_elements trace carries the inner_width fact");
    let inner_height: u64 = serde_json::from_value(spec.call["inner_height"].clone())
        .expect("the initialize_elements trace carries the inner_height fact");
    let canvas_width: u64 = serde_json::from_value(spec.call["canvas_width"].clone())
        .expect("the initialize_elements trace carries the canvas_width fact");
    let canvas_height: u64 = serde_json::from_value(spec.call["canvas_height"].clone())
        .expect("the initialize_elements trace carries the canvas_height fact");
    let read_width: u64 = serde_json::from_value(spec.call["read_width"].clone())
        .expect("the initialize_elements trace carries the read_width fact");
    let read_height: u64 = serde_json::from_value(spec.call["read_height"].clone())
        .expect("the initialize_elements trace carries the read_height fact");
    let vert: String = serde_json::from_value(spec.call["vert"].clone())
        .expect("the initialize_elements trace carries the vert fact");
    let frag: String = serde_json::from_value(spec.call["frag"].clone())
        .expect("the initialize_elements trace carries the frag fact");
    let program_result = option_u64(&spec.call["program_result"]);
    let legs = RefCell::new(Vec::<String>::new());
    initialize_elements(
        inner_width,
        inner_height,
        canvas_width,
        canvas_height,
        &vert,
        &frag,
        {
            let legs = &legs;
            move |i: &str| {
                legs.borrow_mut()
                    .push(format!("root_get_element_by_id:{i}"));
                Some(canvas)
            }
        },
        {
            let legs = &legs;
            move |c: u64, ctx: &str, options: Vec<(&str, bool)>| {
                let opts: Vec<String> = options.iter().map(|(k, v)| format!("{k}:{v}")).collect();
                legs.borrow_mut()
                    .push(format!("get_context_webgl:{c}:{ctx}:{}", opts.join(",")));
                gl
            }
        },
        {
            let legs = &legs;
            move |opt: Option<u64>| {
                let form = match opt {
                    Some(h) => h.to_string(),
                    None => "null".to_string(),
                };
                legs.borrow_mut().push(format!("set_webgl_context:{form}"));
            }
        },
        {
            let legs = &legs;
            move |m: &str| {
                legs.borrow_mut().push(format!("console_error:{m}"));
            }
        },
        {
            let legs = &legs;
            move |c: u64, w: u64| {
                legs.borrow_mut().push(format!("set_width:{c}:{w}"));
            }
        },
        {
            let legs = &legs;
            move |c: u64, h: u64| {
                legs.borrow_mut().push(format!("set_height:{c}:{h}"));
            }
        },
        {
            let legs = &legs;
            move |g: u64, x: u64, y: u64, w: u64, h: u64| {
                legs.borrow_mut()
                    .push(format!("viewport:{g}:{x}:{y}:{w}:{h}"));
            }
        },
        {
            let legs = &legs;
            move |g: u64| {
                legs.borrow_mut().push(format!("enable_blend:{g}"));
            }
        },
        {
            let legs = &legs;
            move |g: u64| {
                legs.borrow_mut().push(format!("blend_func:{g}"));
            }
        },
        {
            let legs = &legs;
            move |g: u64, r: u64, gr: u64, b: u64, a: u64| {
                legs.borrow_mut()
                    .push(format!("clear_color:{g}:{r}:{gr}:{b}:{a}"));
            }
        },
        {
            let legs = &legs;
            move |c: u64| {
                legs.borrow_mut().push(format!("canvas_width_read:{c}"));
                read_width
            }
        },
        {
            let legs = &legs;
            move |c: u64| {
                legs.borrow_mut().push(format!("canvas_height_read:{c}"));
                read_height
            }
        },
        {
            let legs = &legs;
            move |g: u64, v: &str, f: &str| {
                legs.borrow_mut()
                    .push(format!("create_program:{g}:{v}:{f}"));
                program_result
            }
        },
        {
            let legs = &legs;
            move |opt: Option<u64>| {
                let form = match opt {
                    Some(h) => h.to_string(),
                    None => "null".to_string(),
                };
                legs.borrow_mut().push(format!("set_program:{form}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0631 createProgram wiring — the two-shader compile + the
/// link. The compile_shader port forwards ride the SHARED seams (the
/// wire closures serve BOTH compile calls — the call-order counters
/// label the unit-Shader legs: get_compile_status answers VERTEX
/// FIRST + fragment SECOND; the delete_shader counter rides the
/// CALL ORDER — the LEAK quirk: on the abort path the successful
/// shader is NEVER deleted; the link-failure quirk: the status
/// failure logs but STILL RETURNS the program). The abort message +
/// the typo message ride the port-side literals (the wire logs what
/// the seams receive).
pub(in crate::host::equivalence) fn wire_zap_dissolve_create_program(spec: &TraceSpec) -> Verdict {
    let vert_content: String = serde_json::from_value(spec.call["vert_content"].clone())
        .expect("the create_program trace carries the vert_content fact");
    let frag_content: String = serde_json::from_value(spec.call["frag_content"].clone())
        .expect("the create_program trace carries the frag_content fact");
    let vertex_shader_type: u32 = serde_json::from_value(spec.call["vertex_shader_type"].clone())
        .expect("the create_program trace carries the vertex_shader_type fact");
    let fragment_shader_type: u32 =
        serde_json::from_value(spec.call["fragment_shader_type"].clone())
            .expect("the create_program trace carries the fragment_shader_type fact");
    let vertex_compile_status: bool =
        serde_json::from_value(spec.call["vertex_compile_status"].clone())
            .expect("the create_program trace carries the vertex_compile_status fact");
    let fragment_compile_status: bool =
        serde_json::from_value(spec.call["fragment_compile_status"].clone())
            .expect("the create_program trace carries the fragment_compile_status fact");
    let link_status: bool = serde_json::from_value(spec.call["link_status"].clone())
        .expect("the create_program trace carries the link_status fact");
    let program: u64 = serde_json::from_value(spec.call["program"].clone())
        .expect("the create_program trace carries the program handle");
    let info_log: String = serde_json::from_value(spec.call["info_log"].clone())
        .expect("the create_program trace carries the info_log fact");
    let program_info_log: String = serde_json::from_value(spec.call["program_info_log"].clone())
        .expect("the create_program trace carries the program_info_log fact");
    let legs = RefCell::new(Vec::<String>::new());
    let status_counter = Cell::new(0usize);
    let delete_counter = Cell::new(0usize);
    let attach_counter = Cell::new(0usize);
    let detach_counter = Cell::new(0usize);
    let result = create_program(
        &vert_content,
        &frag_content,
        vertex_shader_type,
        fragment_shader_type,
        {
            let legs = &legs;
            move |t: u32| {
                legs.borrow_mut().push(format!("create_shader:{t}"));
                Shader
            }
        },
        {
            let legs = &legs;
            move |_s: Shader, src: &str| {
                legs.borrow_mut().push(format!("shader_source:{src}"));
            }
        },
        {
            let legs = &legs;
            move |_s: Shader| {
                legs.borrow_mut().push("compile".to_string());
            }
        },
        {
            let legs = &legs;
            move |_s: Shader| -> bool {
                let n = status_counter.get();
                status_counter.set(n + 1);
                legs.borrow_mut().push("get_compile_status".to_string());
                if n == 0 {
                    vertex_compile_status
                } else {
                    fragment_compile_status
                }
            }
        },
        {
            let legs = &legs;
            move |_s: Shader| {
                legs.borrow_mut().push("get_info_log".to_string());
                info_log.clone()
            }
        },
        {
            let legs = &legs;
            move |_s: Shader| {
                let n = delete_counter.get() + 1;
                delete_counter.set(n);
                legs.borrow_mut().push(format!("delete_shader:{n}"));
            }
        },
        {
            let legs = &legs;
            move |m: &str, l: &str| {
                legs.borrow_mut().push(format!("console_error:{m}:{l}"));
            }
        },
        {
            let legs = &legs;
            move |m: &str| {
                legs.borrow_mut().push(format!("console_error_msg:{m}"));
            }
        },
        {
            let legs = &legs;
            move || {
                legs.borrow_mut().push("create_program".to_string());
                program
            }
        },
        {
            let legs = &legs;
            move |_p: u64, _s: Shader| {
                let n = attach_counter.get() + 1;
                attach_counter.set(n);
                legs.borrow_mut().push(format!("attach_shader:{n}"));
            }
        },
        {
            let legs = &legs;
            move |p: u64| {
                legs.borrow_mut().push(format!("link_program:{p}"));
            }
        },
        {
            let legs = &legs;
            move |_p: u64, _s: Shader| {
                let n = detach_counter.get() + 1;
                detach_counter.set(n);
                legs.borrow_mut().push(format!("detach_shader:{n}"));
            }
        },
        {
            let legs = &legs;
            move |p: u64| {
                legs.borrow_mut().push(format!("get_link_status:{p}"));
                link_status
            }
        },
        {
            let legs = &legs;
            move |p: u64| {
                legs.borrow_mut().push(format!("get_program_info_log:{p}"));
                program_info_log.clone()
            }
        },
    );
    let rendered = match result {
        Some(h) => Value::from(h),
        None => Value::Null,
    };
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, rendered),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- the Q0639 dissolve trigger + the Q0635 bindParameters
// particle-binder ---

/// The Q0639 dissolve wiring — the one-shot lifecycle trigger: the
/// SILENT guard (zero legs) + the LATCH BEFORE the zero-check (the
/// zero-size SKIP path latches TOO — a second dissolve NEVER fires) +
/// the capture canvas chain + the resize forward (the SAME
/// canvas.width/height setter — the f64 seams carry the RAW rect
/// values; a NEGATIVE dimension passes the STRICT === 0 guard —
/// quirk, not fixed) + the drawWindow SUMS (port-side) + the bg
/// literal + the loadTexture/bindParameters forwards + the
/// #animationStartTime = -1 + the request_draw forward (the rAF
/// host model — the handle DISCARDED). The NULL-canvas THROW class
/// stays UNTRACEABLE (the expect documents the contract).
pub(in crate::host::equivalence) fn wire_zap_dissolve_dissolve(spec: &TraceSpec) -> Verdict {
    let element = option_u64(&spec.call["element"]);
    let initialized: bool = serde_json::from_value(spec.call["initialized"].clone())
        .expect("the dissolve trace carries the initialized flag");
    let has_triggered: bool = serde_json::from_value(spec.call["has_triggered"].clone())
        .expect("the dissolve trace carries the has_triggered flag");
    let inner_width: u64 = serde_json::from_value(spec.call["inner_width"].clone())
        .expect("the dissolve trace carries the inner_width fact");
    let inner_height: u64 = serde_json::from_value(spec.call["inner_height"].clone())
        .expect("the dissolve trace carries the inner_height fact");
    let canvas_width: u64 = serde_json::from_value(spec.call["canvas_width"].clone())
        .expect("the dissolve trace carries the canvas_width fact");
    let canvas_height: u64 = serde_json::from_value(spec.call["canvas_height"].clone())
        .expect("the dissolve trace carries the canvas_height fact");
    let webgl = option_u64(&spec.call["webgl"]);
    let scroll_x = f64_from_call(spec.call["scroll_x"].clone());
    let scroll_y = f64_from_call(spec.call["scroll_y"].clone());
    let rect = rect_quad(&spec.call["rect"]);
    let capture: u64 = serde_json::from_value(spec.call["capture"].clone())
        .expect("the dissolve trace carries the capture handle");
    let ctx: u64 = serde_json::from_value(spec.call["ctx"].clone())
        .expect("the dissolve trace carries the ctx handle");
    let canvas: u64 = serde_json::from_value(spec.call["canvas"].clone())
        .expect("the dissolve trace carries the canvas handle");
    let legs_rc: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    dissolve(
        element,
        initialized,
        has_triggered,
        inner_width,
        inner_height,
        canvas_width,
        canvas_height,
        webgl,
        scroll_x,
        scroll_y,
        {
            let legs = legs_rc.clone();
            move |e: u64| {
                legs.borrow_mut().push(format!("element_rect:{e}"));
                rect
            }
        },
        {
            let legs = legs_rc.clone();
            move |m: &str| {
                legs.borrow_mut().push(format!("console_warn:{m}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move |tag: &str| {
                legs.borrow_mut().push(format!("create_element:{tag}"));
                capture
            }
        },
        {
            let legs = legs_rc.clone();
            move |c: u64, w: f64| {
                legs.borrow_mut()
                    .push(format!("set_width:{c}:{}", render_f64_leg(w)));
            }
        },
        {
            let legs = legs_rc.clone();
            move |c: u64, h: f64| {
                legs.borrow_mut()
                    .push(format!("set_height:{c}:{}", render_f64_leg(h)));
            }
        },
        {
            let legs = legs_rc.clone();
            move |c: u64| {
                legs.borrow_mut().push(format!("get_context_2d:{c}"));
                ctx
            }
        },
        {
            let legs = legs_rc.clone();
            move |i: &str| {
                legs.borrow_mut()
                    .push(format!("root_get_element_by_id:{i}"));
                Some(canvas)
            }
        },
        {
            let legs = legs_rc.clone();
            move |c: u64, l: f64, t: f64, w: f64, h: f64, bg: &str| {
                legs.borrow_mut().push(format!(
                    "draw_window:{c}:{}:{}:{}:{}:{bg}",
                    render_f64_leg(l),
                    render_f64_leg(t),
                    render_f64_leg(w),
                    render_f64_leg(h)
                ));
            }
        },
        {
            let legs = legs_rc.clone();
            move |cap: u64| {
                legs.borrow_mut().push(format!("load_texture:{cap}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move |e: u64| {
                legs.borrow_mut().push(format!("bind_parameters:{e}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move || {
                legs.borrow_mut().push("set_has_triggered".to_string());
            }
        },
        {
            let legs = legs_rc.clone();
            move || {
                legs.borrow_mut().push("set_on_complete".to_string());
            }
        },
        {
            let legs = legs_rc.clone();
            move |g: u64, x: u64, y: u64, w: u64, h: u64| {
                legs.borrow_mut()
                    .push(format!("viewport:{g}:{x}:{y}:{w}:{h}"));
            }
        },
        {
            let legs = legs_rc.clone();
            move |v: f64| {
                legs.borrow_mut()
                    .push(format!("set_animation_start_time:{}", render_f64_leg(v)));
            }
        },
        {
            let legs = legs_rc.clone();
            move |t: f64| {
                legs.borrow_mut()
                    .push(format!("draw_callback:{}", render_f64_leg(t)));
            }
        },
        {
            let legs = legs_rc.clone();
            move |boxed: Box<dyn FnOnce(f64) + 'static>| -> u64 {
                legs.borrow_mut()
                    .push("request_animation_frame".to_string());
                boxed(RAF_T);
                0
            }
        },
    );
    let observed = legs_rc.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0635 bindParameters wiring — the particle-grid binder: the
/// element_rect read + the useProgram + the EIGHT setUniform1f
/// forwards (the names VERBATIM port-side — the wire logs what the
/// seams receive) + the CONDITIONAL deleteBuffer + the
/// createBuffer/bindBuffer/bufferData chain (the indices ride — the
/// sequential integers port-side) + the getAttribLocation
/// «a_ParticleIndex» + the enableVertexAttribArray + the
/// vertexAttribPointer (the 1/false/0/0 literals port-side). The
/// result: the written pair [count, buffer].
pub(in crate::host::equivalence) fn wire_zap_dissolve_bind_parameters(spec: &TraceSpec) -> Verdict {
    let element: u64 = serde_json::from_value(spec.call["element"].clone())
        .expect("the bind_parameters trace carries the element handle");
    let gl: u64 = serde_json::from_value(spec.call["gl"].clone())
        .expect("the bind_parameters trace carries the gl handle");
    let duration = f64_from_call(spec.call["duration"].clone());
    let inner_width = f64_from_call(spec.call["inner_width"].clone());
    let inner_height = f64_from_call(spec.call["inner_height"].clone());
    let program: u64 = serde_json::from_value(spec.call["program"].clone())
        .expect("the bind_parameters trace carries the program handle");
    let existing_buffer = option_u64(&spec.call["existing_buffer"]);
    let new_buffer: u64 = serde_json::from_value(spec.call["new_buffer"].clone())
        .expect("the bind_parameters trace carries the new_buffer handle");
    let attrib_location: i32 = serde_json::from_value(spec.call["attrib_location"].clone())
        .expect("the bind_parameters trace carries the attrib_location fact");
    let rect = rect_quad(&spec.call["rect"]);
    let legs = RefCell::new(Vec::<String>::new());
    let (count, buffer) = bind_parameters(
        element,
        gl,
        duration,
        inner_width,
        inner_height,
        program,
        existing_buffer,
        {
            let legs = &legs;
            move |e: u64| {
                legs.borrow_mut().push(format!("element_rect:{e}"));
                rect
            }
        },
        {
            let legs = &legs;
            move |g: u64, p: u64| {
                legs.borrow_mut().push(format!("use_program:{g}:{p}"));
            }
        },
        {
            let legs = &legs;
            move |n: &str| {
                legs.borrow_mut().push(format!("get_uniform_location:{n}"));
                UniformLocation
            }
        },
        {
            let legs = &legs;
            move |_loc: UniformLocation, v: f64| {
                legs.borrow_mut()
                    .push(format!("uniform_1f:{}", render_f64_leg(v)));
            }
        },
        {
            let legs = &legs;
            move |g: u64, b: u64| {
                legs.borrow_mut().push(format!("delete_buffer:{g}:{b}"));
            }
        },
        {
            let legs = &legs;
            move |g: u64| {
                legs.borrow_mut().push(format!("create_buffer:{g}"));
                new_buffer
            }
        },
        {
            let legs = &legs;
            move |g: u64, b: u64| {
                legs.borrow_mut().push(format!("bind_array_buffer:{g}:{b}"));
            }
        },
        {
            let legs = &legs;
            move |g: u64, indices: &[f64]| {
                let joined: Vec<String> = indices.iter().map(|v| render_f64_leg(*v)).collect();
                legs.borrow_mut()
                    .push(format!("buffer_data:{g}:{}", joined.join(",")));
            }
        },
        {
            let legs = &legs;
            move |g: u64, p: u64, name: &str| {
                legs.borrow_mut()
                    .push(format!("get_attrib_location:{g}:{p}:{name}"));
                attrib_location
            }
        },
        {
            let legs = &legs;
            move |g: u64, loc: i32| {
                legs.borrow_mut()
                    .push(format!("enable_vertex_attrib_array:{g}:{loc}"));
            }
        },
        {
            let legs = &legs;
            move |g: u64, loc: i32, size: i32, normalized: bool, stride: u64, offset: u64| {
                legs.borrow_mut().push(format!(
                    "vertex_attrib_pointer:{g}:{loc}:{size}:{normalized}:{stride}:{offset}"
                ));
            }
        },
    );
    let rendered = json!([count, buffer]);
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, rendered),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
