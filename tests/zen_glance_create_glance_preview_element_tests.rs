// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#createGlancePreviewElement(src)` —
// `src/zen/glance/ZenGlanceManager.mjs:700` (Q1238 — size 10):
// the XUL «image» element + the «src» attribute + the «div»
// parent with the «zen-glance-element-preview» class + the
// appendChild — 5 legs; the return value is the PARENT handle.
// Citation: ZenGlanceManager.mjs:700 — the queue row Q1238 (own
// line, exact, no range). Pins from probe b222_probe.js P1 (Node
// v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::create_glance_preview_element;
use std::cell::RefCell;

/// The IN-TEST reference — the 5-leg sequence.
fn ref_cpe(src: u64, image: u64, parent: u64) -> Vec<String> {
    vec![
        "createXULElement:image".to_string(),
        format!("setAttribute:{image}:src:{src}"),
        "createElement:div".to_string(),
        format!("classAdd:{parent}:zen-glance-element-preview"),
        format!("appendChild:{parent}:{image}"),
    ]
}

fn run_cpe(order: &RefCell<Vec<String>>, src: u64, image_result: u64, parent_result: u64) -> u64 {
    create_glance_preview_element(
        src,
        |tag| {
            order.borrow_mut().push(format!("createXULElement:{tag}"));
            image_result
        },
        |owner, name, value| {
            order
                .borrow_mut()
                .push(format!("setAttribute:{owner}:{name}:{value}"));
        },
        |tag| {
            order.borrow_mut().push(format!("createElement:{tag}"));
            parent_result
        },
        |owner, cls| order.borrow_mut().push(format!("classAdd:{owner}:{cls}")),
        |parent, child| {
            order
                .borrow_mut()
                .push(format!("appendChild:{parent}:{child}"));
        },
    )
}

#[test]
fn unit_reference_five_legs() {
    // P1: the reference 5-leg sequence matches the harness.
    let order = RefCell::new(Vec::new());
    let result = run_cpe(&order, 11, 22, 33);
    assert_eq!(*order.borrow(), ref_cpe(11, 22, 33));
    assert_eq!(order.borrow().len(), 5);
    assert_eq!(result, 33);
}

#[test]
fn order_exact_sequence() {
    // P1: the EXACT order — XUL image → src attr → div parent →
    // class add → appendChild.
    let order = RefCell::new(Vec::new());
    run_cpe(&order, 11, 22, 33);
    assert_eq!(
        *order.borrow(),
        vec![
            "createXULElement:image",
            "setAttribute:22:src:11",
            "createElement:div",
            "classAdd:33:zen-glance-element-preview",
            "appendChild:33:22",
        ]
    );
}

#[test]
fn verbatim_literals() {
    // P1: «image»/«src»/«div»/«zen-glance-element-preview» are
    // VERBATIM (the port owns them).
    let order = RefCell::new(Vec::new());
    run_cpe(&order, 1, 2, 3);
    let legs = order.borrow();
    assert!(legs.contains(&"createXULElement:image".to_string()));
    assert!(legs.contains(&"createElement:div".to_string()));
    assert!(legs.contains(&"classAdd:3:zen-glance-element-preview".to_string()));
}

#[test]
fn return_parent_handle() {
    // P1: the return value is the PARENT handle (the div — NOT
    // the image).
    let order = RefCell::new(Vec::new());
    let result = run_cpe(&order, 11, 22, 33);
    assert_eq!(result, 33);
    assert_ne!(result, 22);
}

#[test]
fn src_flows_into_set_attribute() {
    // P1: the src handle flows into the setAttribute VALUE leg
    // (the image owner + the «src» name are fixed).
    let order = RefCell::new(Vec::new());
    run_cpe(&order, 999, 22, 33);
    assert!(order
        .borrow()
        .contains(&"setAttribute:22:src:999".to_string()));
}

#[test]
fn image_created_before_parent() {
    // P1: the XUL image leg PRECEDES the div parent leg (the JS
    // source order — the image exists before the parent query).
    let order = RefCell::new(Vec::new());
    run_cpe(&order, 1, 2, 3);
    let legs = order.borrow();
    assert!(legs[0].starts_with("createXULElement:"));
    assert!(legs[2].starts_with("createElement:"));
}

#[test]
fn literal_leg_counts() {
    // The counts: EXACTLY 1 createXULElement + 1 setAttribute +
    // 1 createElement + 1 classAdd + 1 appendChild = 5 legs.
    let order = RefCell::new(Vec::new());
    run_cpe(&order, 1, 2, 3);
    let legs = order.borrow();
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("createXULElement"))
            .count(),
        1
    );
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("createElement"))
            .count(),
        1
    );
    assert_eq!(
        legs.iter().filter(|l| l.starts_with("appendChild")).count(),
        1
    );
}

#[test]
fn purity_x1000() {
    // 1000 iterations — ALWAYS 5 legs; the return stable.
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        let result = run_cpe(&order, i, i + 1, i + 2);
        let legs = order.borrow();
        assert_eq!(legs.len(), 5, "iteration {i}");
        assert_eq!(*legs, ref_cpe(i, i + 1, i + 2), "iteration {i}");
        assert_eq!(result, i + 2, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles — the legs carry them verbatim.
    let order = RefCell::new(Vec::new());
    let result = run_cpe(&order, u64::MAX, u64::MAX, u64::MAX);
    assert_eq!(result, u64::MAX);
    assert!(order
        .borrow()
        .contains(&format!("setAttribute:{}:src:{}", u64::MAX, u64::MAX)));
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    let zero_result = run_cpe(&zero, 0, 0, 0);
    assert_eq!(zero.borrow().len(), 5);
    assert_eq!(zero_result, 0);
}
