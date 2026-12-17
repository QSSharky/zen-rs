// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#handleElementPreview(data)` —
// `src/zen/glance/ZenGlanceManager.mjs:717` (Q1239 — size 12):
// the `!data.elementData` GUARD (None → ZERO legs + None) + the
// createGlancePreviewElement delegation + the browserWrapper
// prepend + the glances-map elementImageData field set + the
// return — 3 legs on the Some path. Citation:
// ZenGlanceManager.mjs:717 — the queue row Q1239 (own line,
// exact, no range). Pins from probe b222_probe.js P2 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::handle_element_preview;
use std::cell::RefCell;

/// The IN-TEST reference — the 3-leg Some-path sequence.
fn ref_he(data: u64, wrapper: u64, glance_id: u64, image: u64) -> Vec<String> {
    vec![
        format!("createPreview:{data}"),
        format!("prepend:{wrapper}:{image}"),
        format!("setElementImageData:{glance_id}:{data}"),
    ]
}

fn run_he(
    order: &RefCell<Vec<String>>,
    element_data: Option<u64>,
    wrapper: u64,
    glance_id: u64,
    image_result: u64,
) -> Option<u64> {
    handle_element_preview(
        element_data,
        wrapper,
        glance_id,
        |data| {
            order.borrow_mut().push(format!("createPreview:{data}"));
            image_result
        },
        |owner, child| {
            order.borrow_mut().push(format!("prepend:{owner}:{child}"));
        },
        |id, data| {
            order
                .borrow_mut()
                .push(format!("setElementImageData:{id}:{data}"));
        },
    )
}

#[test]
fn unit_reference_some_path() {
    // P2: the reference Some-path sequence matches the harness.
    let order = RefCell::new(Vec::new());
    let result = run_he(&order, Some(44), 55, 66, 77);
    assert_eq!(*order.borrow(), ref_he(44, 55, 66, 77));
    assert_eq!(order.borrow().len(), 3);
    assert_eq!(result, Some(77));
}

#[test]
fn order_exact_sequence() {
    // P2: the EXACT order — createPreview → prepend →
    // setElementImageData.
    let order = RefCell::new(Vec::new());
    run_he(&order, Some(44), 55, 66, 77);
    assert_eq!(
        *order.borrow(),
        vec![
            "createPreview:44",
            "prepend:55:77",
            "setElementImageData:66:44",
        ]
    );
}

#[test]
fn guard_null_zero_legs() {
    // P2: the NULL guard corner — ZERO legs + None (the seam
    // NEVER called — the probe P2 null witness).
    let order = RefCell::new(Vec::new());
    let result = run_he(&order, None, 55, 66, 77);
    assert_eq!(order.borrow().len(), 0);
    assert_eq!(result, None);
}

#[test]
fn pair_difference_vs_add_port() {
    // P2: the PAIR pin — handle_element_preview carries the
    // setElementImageData leg (3 legs) while the add_element_
    // preview variant carries TWO (the map set is the difference
    // — FINDINGS B222 pair-различие).
    let he_order = RefCell::new(Vec::new());
    run_he(&he_order, Some(44), 55, 66, 77);
    let ae_order = RefCell::new(Vec::new());
    rewritten_rust::zen::glance::add_element_preview(
        Some(44),
        55,
        |data| {
            ae_order.borrow_mut().push(format!("createPreview:{data}"));
            77
        },
        |owner, child| {
            ae_order
                .borrow_mut()
                .push(format!("prepend:{owner}:{child}"));
        },
    );
    assert_eq!(he_order.borrow().len(), 3);
    assert_eq!(ae_order.borrow().len(), 2);
    assert!(he_order.borrow()[2].starts_with("setElementImageData"));
}

#[test]
fn glance_id_flows_into_map_set() {
    // P2: the current_glance_id flows into the setElementImageData
    // leg (the map-get key — host-side resolution).
    let order = RefCell::new(Vec::new());
    run_he(&order, Some(1), 2, 999, 3);
    assert!(order
        .borrow()
        .contains(&"setElementImageData:999:1".to_string()));
}

#[test]
fn return_image_handle() {
    // P2: the return value is the IMAGE handle (the created
    // preview element — NOT the wrapper).
    let order = RefCell::new(Vec::new());
    let result = run_he(&order, Some(44), 55, 66, 77);
    assert_eq!(result, Some(77));
}

#[test]
fn data_flows_twice() {
    // P2: the element_data flows into BOTH the createPreview leg
    // AND the setElementImageData leg (the same value — the JS
    // `data.elementData` double use).
    let order = RefCell::new(Vec::new());
    run_he(&order, Some(88), 55, 66, 77);
    let legs = order.borrow();
    assert_eq!(legs[0], "createPreview:88");
    assert!(legs[2].ends_with(":88"));
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the Some path ALWAYS 3 legs; the null
    // path ALWAYS 0 (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_he(&order, Some(i), i + 1, i + 2, i + 3);
        assert_eq!(order.borrow().len(), 3, "iteration {i}");
        let null_order = RefCell::new(Vec::new());
        run_he(&null_order, None, i, i + 1, i + 2);
        assert_eq!(null_order.borrow().len(), 0, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles — the legs carry them verbatim.
    let order = RefCell::new(Vec::new());
    let result = run_he(&order, Some(u64::MAX), u64::MAX, u64::MAX, u64::MAX);
    assert_eq!(result, Some(u64::MAX));
    assert!(order
        .borrow()
        .contains(&format!("setElementImageData:{}:{}", u64::MAX, u64::MAX)));
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    run_he(&zero, Some(0), 0, 0, 0);
    assert_eq!(zero.borrow().len(), 3);
}
