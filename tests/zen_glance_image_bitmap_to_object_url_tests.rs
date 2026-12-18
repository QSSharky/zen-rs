// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `async #imageBitmapToObjectURL
// (imageBitmap)` — `src/zen/glance/ZenGlanceManager.mjs:1237`
// (Q1260 — size 12 — ASYNC): the OffscreenCanvas + getContext
// «2d» + drawImage(0, 0) + the AWAIT convertToBlob «image/png»
// (ORDERED seam) + close AFTER the await + createObjectURL —
// 6 legs. Citation: ZenGlanceManager.mjs:1237 — the queue row
// Q1260 (own line, exact, no range). Pins from probe b224_probe.js
// P1 (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::glance::image_bitmap_to_object_url;
use std::cell::RefCell;

/// The IN-TEST reference — the 6-leg async chain.
fn ref_ibu(bitmap: u64, width: u64, height: u64, canvas: u64, ctx: u64, blob: u64) -> Vec<String> {
    vec![
        format!("createOffscreenCanvas:{width}:{height}"),
        format!("getContext:{canvas}:2d"),
        format!("drawImage:{ctx}:{bitmap}:0:0"),
        format!("convertToBlob:{canvas}:image/png"),
        format!("closeImageBitmap:{bitmap}"),
        format!("createObjectURL:{blob}"),
    ]
}

fn run_ibu(
    order: &RefCell<Vec<String>>,
    bitmap: u64,
    width: u64,
    height: u64,
    canvas_result: u64,
    ctx_result: u64,
    blob_result: u64,
) -> u64 {
    image_bitmap_to_object_url(
        bitmap,
        width,
        height,
        |w, h| {
            order
                .borrow_mut()
                .push(format!("createOffscreenCanvas:{w}:{h}"));
            canvas_result
        },
        |owner, context| {
            order
                .borrow_mut()
                .push(format!("getContext:{owner}:{context}"));
            ctx_result
        },
        |context, bmp, x, y| {
            order
                .borrow_mut()
                .push(format!("drawImage:{context}:{bmp}:{x}:{y}"));
        },
        |owner, mime| {
            order
                .borrow_mut()
                .push(format!("convertToBlob:{owner}:{mime}"));
            blob_result
        },
        |bmp| order.borrow_mut().push(format!("closeImageBitmap:{bmp}")),
        |blob| {
            order.borrow_mut().push(format!("createObjectURL:{blob}"));
            blob.wrapping_add(1000)
        },
    )
}

#[test]
fn unit_reference_six_legs() {
    // P1: the reference 6-leg chain matches the harness.
    let order = RefCell::new(Vec::new());
    let result = run_ibu(&order, 11, 22, 33, 44, 55, 66);
    assert_eq!(*order.borrow(), ref_ibu(11, 22, 33, 44, 55, 66));
    assert_eq!(order.borrow().len(), 6);
    assert_eq!(result, 1066);
}

#[test]
fn order_exact_sequence() {
    // P1: the EXACT order — canvas → context → drawImage →
    // convertToBlob (the AWAIT point) → close → createObjectURL.
    let order = RefCell::new(Vec::new());
    run_ibu(&order, 11, 22, 33, 44, 55, 66);
    assert_eq!(
        *order.borrow(),
        vec![
            "createOffscreenCanvas:22:33",
            "getContext:44:2d",
            "drawImage:55:11:0:0",
            "convertToBlob:44:image/png",
            "closeImageBitmap:11",
            "createObjectURL:66",
        ]
    );
}

#[test]
fn verbatim_literals() {
    // P1: «2d» + «image/png» + the 0/0 pair are VERBATIM.
    let order = RefCell::new(Vec::new());
    run_ibu(&order, 1, 2, 3, 4, 5, 6);
    let legs = order.borrow();
    assert!(legs.contains(&"getContext:4:2d".to_string()));
    assert!(legs.contains(&"convertToBlob:4:image/png".to_string()));
    assert!(legs.contains(&"drawImage:5:1:0:0".to_string()));
}

#[test]
fn await_before_close_order_quirk() {
    // P1: the convertToBlob (AWAIT) leg PRECEDES the
    // closeImageBitmap leg (the order quirk — the close runs
    // AFTER the await resolves).
    let order = RefCell::new(Vec::new());
    run_ibu(&order, 11, 22, 33, 44, 55, 66);
    let legs = order.borrow();
    assert!(legs[3].starts_with("convertToBlob:"));
    assert!(legs[4].starts_with("closeImageBitmap:"));
}

#[test]
fn dims_flow_into_canvas() {
    // P1: the width/height flow into the createOffscreenCanvas
    // leg (the bitmap dims — host-side read).
    let order = RefCell::new(Vec::new());
    run_ibu(&order, 1, 999, 888, 4, 5, 6);
    assert!(order
        .borrow()
        .contains(&"createOffscreenCanvas:999:888".to_string()));
}

#[test]
fn return_url_flows_from_blob() {
    // P1: the return value is the createObjectURL result (the
    // URL handle — the blob flows into it).
    let order = RefCell::new(Vec::new());
    let result = run_ibu(&order, 11, 22, 33, 44, 55, 66);
    assert_eq!(result, 1066);
    assert!(order.borrow()[5].starts_with("createObjectURL:66"));
}

#[test]
fn literal_leg_counts() {
    // The counts: EXACTLY 1 per seam type = 6 legs (the async
    // chain — no duplicated registrations).
    let order = RefCell::new(Vec::new());
    run_ibu(&order, 1, 2, 3, 4, 5, 6);
    let legs = order.borrow();
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("createOffscreenCanvas"))
            .count(),
        1
    );
    assert_eq!(
        legs.iter().filter(|l| l.starts_with("getContext")).count(),
        1
    );
    assert_eq!(
        legs.iter().filter(|l| l.starts_with("drawImage")).count(),
        1
    );
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("convertToBlob"))
            .count(),
        1
    );
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("closeImageBitmap"))
            .count(),
        1
    );
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("createObjectURL"))
            .count(),
        1
    );
}

#[test]
fn purity_x1000() {
    // 1000 iterations — ALWAYS 6 legs; the chain stable.
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        let result = run_ibu(&order, i, i + 1, i + 2, i + 3, i + 4, i + 5);
        let legs = order.borrow();
        assert_eq!(legs.len(), 6, "iteration {i}");
        assert_eq!(
            *legs,
            ref_ibu(i, i + 1, i + 2, i + 3, i + 4, i + 5),
            "iteration {i}"
        );
        assert_eq!(result, i + 5 + 1000, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles — the legs carry them verbatim.
    let order = RefCell::new(Vec::new());
    let result = run_ibu(
        &order,
        u64::MAX,
        u64::MAX,
        u64::MAX,
        u64::MAX,
        u64::MAX,
        u64::MAX,
    );
    assert_eq!(result, u64::MAX.wrapping_add(1000));
    assert!(order
        .borrow()
        .contains(&format!("createOffscreenCanvas:{}:{}", u64::MAX, u64::MAX)));
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    run_ibu(&zero, 0, 0, 0, 0, 0, 0);
    assert_eq!(zero.borrow().len(), 6);
}
