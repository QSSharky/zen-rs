// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#getImageData(image)` —
// `src/zen/boosts/ZenZapDissolve.sys.mjs:305` (Q0633 — size 11, SYNC):
// the id leg via the Q0641 DONE get_element_by_id port DIRECT; the
// ownerDocument → createElement chain; the width/height writes; the
// «2d» context; the drawImage 0,0 literals; the getImageData
// read-after-write reuse; the ImageData handle return. Pins from probe
// b260_probe.js G1–G12 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::boosts::get_image_data;
use std::cell::RefCell;

fn run(
    image_width: u64,
    image_height: u64,
    element: Option<u64>,
    log: &RefCell<Vec<String>>,
) -> u64 {
    get_image_data(
        9,
        image_width,
        image_height,
        |id| {
            log.borrow_mut().push(format!("id:{id}"));
            element
        },
        |el| {
            log.borrow_mut().push(format!("ownerDoc:{el}"));
            55
        },
        |doc, tag| {
            log.borrow_mut().push(format!("create:{doc}:{tag}"));
            66
        },
        |canvas, w| log.borrow_mut().push(format!("width:{canvas}:{w}")),
        |canvas, h| log.borrow_mut().push(format!("height:{canvas}:{h}")),
        |canvas, ctx| {
            log.borrow_mut().push(format!("context:{canvas}:{ctx}"));
            77
        },
        |ctx, image, x, y| {
            log.borrow_mut()
                .push(format!("drawImage:{ctx}:{image}:{x}:{y}"))
        },
        |ctx, x, y, w, h| {
            log.borrow_mut()
                .push(format!("imageData:{ctx}:{x}:{y}:{w}:{h}"));
            88
        },
    )
}

#[test]
fn unit_id_literal_verbatim_first() {
    // G1: the id leg rides the DONE get_element_by_id port DIRECT — the
    // «zen-zap-dissolve-canvas» literal VERBATIM, FIRST leg.
    let log = RefCell::new(Vec::<String>::new());
    run(64, 32, Some(11), &log);
    assert_eq!(log.borrow()[0], "id:zen-zap-dissolve-canvas");
}

#[test]
fn unit_leg_chain_order() {
    // G11: the FULL EIGHT-leg chain in source order; G9: the ImageData
    // handle returns VERBATIM.
    let log = RefCell::new(Vec::<String>::new());
    let ret = run(64, 32, Some(11), &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "id:zen-zap-dissolve-canvas".to_string(),
            "ownerDoc:11".to_string(),
            "create:55:canvas".to_string(),
            "width:66:64".to_string(),
            "height:66:32".to_string(),
            "context:66:2d".to_string(),
            "drawImage:77:9:0:0".to_string(),
            "imageData:77:0:0:64:32".to_string(),
        ]
    );
    assert_eq!(ret, 88);
}

#[test]
fn unit_width_height_writes() {
    // G4/G5: the writes carry the image dimensions (the parameters).
    let log = RefCell::new(Vec::<String>::new());
    run(512, 288, Some(11), &log);
    let legs = log.borrow();
    assert_eq!(legs[3], "width:66:512");
    assert_eq!(legs[4], "height:66:288");
}

#[test]
fn unit_literals_verbatim() {
    // G3/G6/G7: the «canvas» tag + the «2d» context + the drawImage 0,0
    // literals VERBATIM PORT-SIDE.
    let log = RefCell::new(Vec::<String>::new());
    run(64, 32, Some(11), &log);
    let legs = log.borrow();
    assert_eq!(legs[2], "create:55:canvas");
    assert_eq!(legs[5], "context:66:2d");
    assert_eq!(legs[6], "drawImage:77:9:0:0");
}

#[test]
fn unit_read_after_write_reuse() {
    // G8: the getImageData leg — the read-after-write quirk: the
    // dimensions equal the WRITTEN values (the DOM long semantics).
    let log = RefCell::new(Vec::<String>::new());
    run(300, 150, Some(11), &log);
    assert_eq!(log.borrow()[7], "imageData:77:0:0:300:150");
}

#[test]
#[should_panic(expected = "TypeError")]
fn unit_null_element_panics() {
    // G10: the null element — the JS THROWS TypeError on .ownerDocument;
    // the port documents the contract via the expect.
    let log = RefCell::new(Vec::<String>::new());
    run(1, 1, None, &log);
}

#[test]
fn purity_1000_stable_fold() {
    // G12 / purity x1000: repeated calls with the same input produce
    // IDENTICAL legs — the stable fold, no drift.
    for i in 0..1000 {
        let w = (i % 13) as u64;
        let h = (i % 7) as u64;
        let a = RefCell::new(Vec::<String>::new());
        let b = RefCell::new(Vec::<String>::new());
        let ra = run(w, h, Some(11), &a);
        let rb = run(w, h, Some(11), &b);
        assert_eq!(*a.borrow(), *b.borrow(), "case {i}");
        assert_eq!(ra, rb, "case {i}");
        assert_eq!(ra, 88, "case {i}");
    }
}
