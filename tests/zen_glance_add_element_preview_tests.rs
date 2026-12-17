// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#addElementPreview(elementImageData)`
// — `src/zen/glance/ZenGlanceManager.mjs:1359` (Q1265 — size 8):
// the JS-TRUTHINESS guard (`if (elementImageData)` — the falsy
// corners null/undefined/""/0 → ZERO legs + None) + the factory
// delegation + the prepend — 2 legs on the truthy path; NO
// glances-map set (the PAIR difference vs handleElementPreview).
// Citation: ZenGlanceManager.mjs:1359 — the queue row Q1265 (own
// line, exact, no range). Pins from probe b222_probe.js P3 (Node
// v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::add_element_preview;
use std::cell::RefCell;

/// The IN-TEST reference — the 2-leg truthy-path sequence.
fn ref_ae(data: u64, wrapper: u64, image: u64) -> Vec<String> {
    vec![
        format!("createPreview:{data}"),
        format!("prepend:{wrapper}:{image}"),
    ]
}

fn run_ae(
    order: &RefCell<Vec<String>>,
    element_image_data: Option<u64>,
    wrapper: u64,
    image_result: u64,
) -> Option<u64> {
    add_element_preview(
        element_image_data,
        wrapper,
        |data| {
            order.borrow_mut().push(format!("createPreview:{data}"));
            image_result
        },
        |owner, child| {
            order.borrow_mut().push(format!("prepend:{owner}:{child}"));
        },
    )
}

#[test]
fn unit_reference_truthy_path() {
    // P3: the reference truthy-path sequence matches the harness.
    let order = RefCell::new(Vec::new());
    let result = run_ae(&order, Some(88), 99, 110);
    assert_eq!(*order.borrow(), ref_ae(88, 99, 110));
    assert_eq!(order.borrow().len(), 2);
    assert_eq!(result, Some(110));
}

#[test]
fn order_exact_sequence() {
    // P3: the EXACT order — createPreview → prepend (the JS
    // source order; NO map-set leg).
    let order = RefCell::new(Vec::new());
    run_ae(&order, Some(88), 99, 110);
    assert_eq!(*order.borrow(), vec!["createPreview:88", "prepend:99:110"]);
}

#[test]
fn truthy_path_return_image() {
    // P3: the truthy path returns the IMAGE handle (the created
    // preview element).
    let order = RefCell::new(Vec::new());
    let result = run_ae(&order, Some(88), 99, 110);
    assert_eq!(result, Some(110));
}

#[test]
fn guard_none_zero_legs() {
    // P3: the None guard corner — ZERO legs + None (the seam
    // NEVER called — the B218 truthiness lesson: the host maps
    // the falsy «»/0 strings to None; the probe P3 falsy
    // witnesses).
    let order = RefCell::new(Vec::new());
    let result = run_ae(&order, None, 99, 110);
    assert_eq!(order.borrow().len(), 0);
    assert_eq!(result, None);
}

#[test]
fn wrapper_flows_into_prepend() {
    // P3: the browser_wrapper flows into the prepend RECEIVER
    // leg (the image is the child).
    let order = RefCell::new(Vec::new());
    run_ae(&order, Some(1), 999, 2);
    assert!(order.borrow().contains(&"prepend:999:2".to_string()));
}

#[test]
fn pair_difference_vs_handle_port() {
    // P3: the PAIR pin — add_element_preview carries TWO legs
    // while the handle_element_preview variant carries THREE
    // (the glances-map set is the handle-only leg — FINDINGS
    // B222 pair-различие).
    let ae_order = RefCell::new(Vec::new());
    run_ae(&ae_order, Some(88), 99, 110);
    let he_order = RefCell::new(Vec::new());
    rewritten_rust::zen::glance::handle_element_preview(
        Some(88),
        99,
        66,
        |data| {
            he_order.borrow_mut().push(format!("createPreview:{data}"));
            110
        },
        |owner, child| {
            he_order
                .borrow_mut()
                .push(format!("prepend:{owner}:{child}"));
        },
        |id, data| {
            he_order
                .borrow_mut()
                .push(format!("setElementImageData:{id}:{data}"));
        },
    );
    assert_eq!(ae_order.borrow().len(), 2);
    assert_eq!(he_order.borrow().len(), 3);
}

#[test]
fn literal_leg_counts() {
    // The counts: EXACTLY 1 createPreview + 1 prepend = 2 legs
    // (the truthy path — no duplicated registrations).
    let order = RefCell::new(Vec::new());
    run_ae(&order, Some(5), 6, 7);
    let legs = order.borrow();
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("createPreview"))
            .count(),
        1
    );
    assert_eq!(legs.iter().filter(|l| l.starts_with("prepend")).count(), 1);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the truthy path ALWAYS 2 legs; the None
    // path ALWAYS 0 (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        let result = run_ae(&order, Some(i), i + 1, i + 2);
        assert_eq!(order.borrow().len(), 2, "iteration {i}");
        assert_eq!(result, Some(i + 2), "iteration {i}");
        let none_order = RefCell::new(Vec::new());
        run_ae(&none_order, None, i, i + 1);
        assert_eq!(none_order.borrow().len(), 0, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles — the legs carry them verbatim.
    let order = RefCell::new(Vec::new());
    let result = run_ae(&order, Some(u64::MAX), u64::MAX, u64::MAX);
    assert_eq!(result, Some(u64::MAX));
    assert!(order
        .borrow()
        .contains(&format!("prepend:{}:{}", u64::MAX, u64::MAX)));
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    run_ae(&zero, Some(0), 0, 0);
    assert_eq!(zero.borrow().len(), 2);
}
