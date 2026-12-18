// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `async #getElementPreviewData(data)` —
// `src/zen/glance/ZenGlanceManager.mjs:474` (Q1227 — size 22 —
// ASYNC): the getBoundingClientRect leg (the (left, top) pair) +
// the in-port IEEE 754 arithmetic (clientX / zoom + left; clientY /
// zoom + top; width / zoom; height / zoom) + the DOMRect
// constructor seam + the scale product (zoom * dpr) + the
// drawSnapshot FIRST ORDERED await seam («transparent» VERBATIM) +
// the imageBitmapToObjectURL SECOND ORDERED await seam — 4 legs;
// the return is the URL handle. Citation: ZenGlanceManager.mjs:474
// — the queue row Q1227 (own line, exact, no range). Pins from
// probe b229_probe.js P2 (Node v24 host-language reimplementation;
// NOT original-code runs).
use rewritten_rust::zen::glance::get_element_preview_data;
use std::cell::RefCell;

#[allow(clippy::too_many_arguments)]
fn run_gepd(
    order: &RefCell<Vec<String>>,
    client_x: f64,
    client_y: f64,
    width: f64,
    height: f64,
    zoom: f64,
    dpr: f64,
    rect_left: f64,
    rect_top: f64,
    bitmap_result: u64,
) -> u64 {
    get_element_preview_data(
        client_x,
        client_y,
        width,
        height,
        zoom,
        dpr,
        || {
            order
                .borrow_mut()
                .push(format!("getBoundingClientRect:{rect_left}:{rect_top}"));
            (rect_left, rect_top)
        },
        |x, y, w, h| {
            order.borrow_mut().push(format!("domRect:{x}:{y}:{w}:{h}"));
            22 // the rect handle.
        },
        |rect, scale, format| {
            order.borrow_mut().push(format!(
                "drawSnapshot:{rect}:{scale}:{format}:{bitmap_result}"
            ));
            bitmap_result
        },
        |bitmap| {
            order
                .borrow_mut()
                .push(format!("imageBitmapToObjectURL:{bitmap}:44"));
            44 // the URL handle.
        },
    )
}

#[test]
fn unit_reference() {
    // P2: the reference 4-leg sequence (zoom 2 + dpr 1.5; the exact
    // arithmetic 10/17/50/100 + the scale 3).
    let order = RefCell::new(Vec::new());
    let result = run_gepd(&order, 10.0, 20.0, 100.0, 200.0, 2.0, 1.5, 5.0, 7.0, 33);
    assert_eq!(result, 44);
    assert_eq!(
        *order.borrow(),
        vec![
            "getBoundingClientRect:5:7",
            "domRect:10:17:50:100",
            "drawSnapshot:22:3:transparent:33",
            "imageBitmapToObjectURL:33:44",
        ]
    );
}

#[test]
fn order_exact_sequence() {
    // P2: the EXACT order — rect leg → DOMRect → snapshot (FIRST
    // await) → bitmap-to-URL (SECOND await; the B224 ORDERED
    // pattern).
    let order = RefCell::new(Vec::new());
    run_gepd(&order, 10.0, 20.0, 100.0, 200.0, 2.0, 1.5, 5.0, 7.0, 33);
    let legs = order.borrow();
    assert!(legs[0].starts_with("getBoundingClientRect:"));
    assert!(legs[1].starts_with("domRect:"));
    assert!(legs[2].starts_with("drawSnapshot:"));
    assert!(legs[3].starts_with("imageBitmapToObjectURL:"));
}

#[test]
fn arithmetic_pinned() {
    // P2: the in-port IEEE 754 arithmetic — x = clientX / zoom +
    // rect.left (10/2+5 = 10); y = 20/2+7 = 17; w = 100/2 = 50;
    // h = 200/2 = 100 (the probe P2 domRect witness).
    let order = RefCell::new(Vec::new());
    run_gepd(&order, 10.0, 20.0, 100.0, 200.0, 2.0, 1.5, 5.0, 7.0, 33);
    assert_eq!(order.borrow()[1], "domRect:10:17:50:100");
}

#[test]
fn scale_product_pinned() {
    // P2: the scale = zoom * dpr (2 * 1.5 = 3 — the «|| 1» dpr-
    // fallback is host-side); the «transparent» VERBATIM format.
    let order = RefCell::new(Vec::new());
    run_gepd(&order, 0.0, 0.0, 0.0, 0.0, 2.0, 1.5, 0.0, 0.0, 33);
    assert!(order.borrow()[2].contains(":3:transparent:"));
}

#[test]
fn rect_leg_values() {
    // P2: the (left, top) pair from the getBoundingClientRect seam
    // flows into the DOMRect arithmetic (5/7 witness — the
    // tabpanels-relative rect quirk).
    let order = RefCell::new(Vec::new());
    run_gepd(&order, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 5.0, 7.0, 33);
    let legs = order.borrow();
    assert_eq!(legs[0], "getBoundingClientRect:5:7");
    // x = 0/1 + 5 = 5; y = 0/1 + 7 = 7.
    assert_eq!(legs[1], "domRect:5:7:0:0");
}

#[test]
fn literal_leg_counts() {
    // The count: ALWAYS 4 legs (no guard branches in this port).
    let order = RefCell::new(Vec::new());
    run_gepd(&order, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 1);
    assert_eq!(order.borrow().len(), 4);
}

#[test]
fn return_is_url_handle() {
    // P2: the return = the imageBitmapToObjectURL result (44 — the
    // SECOND await's value; the null-possibility is host-side —
    // FINDINGS quirk).
    let order = RefCell::new(Vec::new());
    let result = run_gepd(&order, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 33);
    assert_eq!(result, 44);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — ALWAYS 4 legs; the arithmetic stable (zoom
    // 1 — exact; no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_gepd(
            &order,
            i as f64,
            (i + 1) as f64,
            (i + 2) as f64,
            (i + 3) as f64,
            1.0,
            1.0,
            (i + 4) as f64,
            (i + 5) as f64,
            i + 6,
        );
        let legs = order.borrow();
        assert_eq!(legs.len(), 4, "iteration {i}");
        assert_eq!(
            legs[1],
            format!("domRect:{}:{}:{}:{}", 2 * i + 4, 2 * i + 6, i + 2, i + 3),
            "iteration {i}"
        );
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles — the legs carry them verbatim; f64 extreme
    // values 1e15 (EXACT integer < 2^53 — the lesson-7 Display form;
    // the division stays exact).
    let order = RefCell::new(Vec::new());
    let result = run_gepd(
        &order,
        1e15,
        1e15,
        1e15,
        1e15,
        1e15,
        2.0,
        1.0,
        1.0,
        u64::MAX,
    );
    assert_eq!(result, 44);
    let legs = order.borrow();
    // x = 1e15/1e15 + 1 = 2; y = 2; w = 1; h = 1; scale = 2e15.
    assert_eq!(legs[1], "domRect:2:2:1:1");
    assert!(legs[2].starts_with(&format!("drawSnapshot:22:{}:transparent:", 2e15)));
    // Zero handles + zero values.
    let zero = RefCell::new(Vec::new());
    run_gepd(&zero, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0);
    assert_eq!(zero.borrow().len(), 4);
}
