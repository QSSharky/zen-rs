// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `signatureMouseDown(event)` —
// `src/zen/boosts/ZenBoostShareDialog.mjs:398` (Q0436 — size 17, SYNC):
// the isRemovingSignature guard (silent); the coords → points →
// createElementNS → FOUR attributes → append → tail leg order; the SVG
// namespace + «d» template + attribute literals VERBATIM. Pins from
// probe b259_probe.js S1–S7 (Node v24 host-language reimplementation;
// NOT original-code runs).
use rewritten_rust::zen::boosts::signature_mouse_down;
use std::cell::RefCell;

fn run(removing: bool, coords: (f64, f64), order: &RefCell<Vec<String>>) {
    signature_mouse_down(
        removing,
        3,
        || {
            order
                .borrow_mut()
                .push(format!("coords:{}:{}", coords.0, coords.1));
            coords
        },
        |points| {
            let joined: Vec<String> = points.iter().map(|p| format!("{}:{}", p.0, p.1)).collect();
            order
                .borrow_mut()
                .push(format!("points:[{}]", joined.join(",")));
        },
        |ns, tag| {
            order.borrow_mut().push(format!("ns:{ns}:{tag}"));
            77
        },
        |handle, attr, value| {
            order
                .borrow_mut()
                .push(format!("attr:{handle}:{attr}:{value}"));
        },
        |svg, path| order.borrow_mut().push(format!("append:{svg}:{path}")),
        |path| order.borrow_mut().push(format!("currentPath:{path}")),
        |has| order.borrow_mut().push(format!("has:{has}")),
        || order.borrow_mut().push("updateStyle".to_string()),
    );
}

#[test]
fn unit_guard_silent() {
    // S1: the isRemovingSignature guard — SILENT, no legs.
    let order = RefCell::new(Vec::<String>::new());
    run(true, (1.0, 2.0), &order);
    assert!(order.borrow().is_empty());
}

#[test]
fn unit_happy_order_eleven_legs() {
    // S2: the ELEVEN legs in source order.
    let order = RefCell::new(Vec::<String>::new());
    run(false, (10.0, 20.0), &order);
    let legs = order.borrow();
    assert_eq!(legs.len(), 11);
    assert_eq!(legs[0], "coords:10:20");
    assert_eq!(legs[7], "append:3:77");
    assert_eq!(legs[8], "currentPath:77");
    assert_eq!(legs[9], "has:true");
    assert_eq!(legs[10], "updateStyle");
}

#[test]
fn unit_d_template_verbatim() {
    // S2b: the «d» template `M${x} ${y}` VERBATIM port-side.
    let order = RefCell::new(Vec::<String>::new());
    run(false, (10.0, 20.0), &order);
    assert_eq!(order.borrow()[3], "attr:77:d:M10 20");
}

#[test]
fn unit_namespace_and_tag_verbatim() {
    // S3: the SVG namespace URI + «path» tag VERBATIM.
    let order = RefCell::new(Vec::<String>::new());
    run(false, (1.0, 2.0), &order);
    assert_eq!(order.borrow()[2], "ns:http://www.w3.org/2000/svg:path");
}

#[test]
fn unit_d_template_negatives() {
    // S4: the template with negative/fractional coords (the f64 Display
    // == JS number-to-string agreement).
    let order = RefCell::new(Vec::<String>::new());
    run(false, (-5.5, 7.0), &order);
    assert_eq!(order.borrow()[3], "attr:77:d:M-5.5 7");
}

#[test]
fn unit_attribute_literals_and_points() {
    // S5/S6: the THREE attribute literals VERBATIM + the points write =
    // the SINGLE-entry array.
    let order = RefCell::new(Vec::<String>::new());
    run(false, (3.0, 4.0), &order);
    let legs = order.borrow();
    assert_eq!(legs[1], "points:[3:4]");
    assert_eq!(legs[4], "attr:77:fill:none");
    assert_eq!(legs[5], "attr:77:stroke-linecap:round");
    assert_eq!(legs[6], "attr:77:stroke-linejoin:round");
}

#[test]
fn purity_1000_guard_matrix() {
    // Purity x1000: the guard matrix + the legs match the independent
    // reference over the spread — stable answers, no drift.
    for i in 0..1000 {
        let removing = i % 2 == 0;
        let coords = ((i % 13) as f64, (i % 7) as f64);
        let order = RefCell::new(Vec::<String>::new());
        run(removing, coords, &order);
        let legs = order.borrow();
        if removing {
            assert!(legs.is_empty(), "case {i}");
        } else {
            assert_eq!(legs.len(), 11, "case {i}");
            assert_eq!(
                legs[3],
                format!("attr:77:d:M{} {}", coords.0, coords.1),
                "case {i}"
            );
            assert_eq!(legs[10], "updateStyle", "case {i}");
        }
    }
}
