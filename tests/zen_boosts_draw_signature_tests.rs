// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `drawSignature({ viewBox, paths })` —
// `src/zen/boosts/ZenBoostReceiveDialog.mjs:103` (Q0419 — size 15, SYNC;
// the ReceiveDialog→share_dialog import-path affinity per the
// Q0418/Q0420 precedent): the viewBox leg FIRST (null→«null» DOM
// ToString coercion); the per-path SIX-leg block (ns → d → fill →
// linecap → linejoin → append); the SVG namespace + the attribute
// literals VERBATIM. Pins from probe b259_probe.js D1–D6 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::{draw_signature, SerializedSignature};
use std::cell::RefCell;

const SVG_NS: &str = "http://www.w3.org/2000/svg";

fn run(view_box: Option<&str>, paths: &[&str], log: &RefCell<Vec<String>>) {
    let signature = SerializedSignature {
        view_box: view_box.map(str::to_string),
        paths: paths.iter().map(|p| p.to_string()).collect(),
    };
    draw_signature(
        &signature,
        3,
        |ns, tag| {
            log.borrow_mut().push(format!("ns:{ns}:{tag}"));
            77
        },
        |handle, attr, value| {
            log.borrow_mut()
                .push(format!("attr:{handle}:{attr}:{value}"))
        },
        |svg, path| log.borrow_mut().push(format!("append:{svg}:{path}")),
    );
}

fn per_path_reference(d: &str) -> Vec<String> {
    // Independent reference (probe D2): the SIX-leg per-path block.
    vec![
        format!("ns:{SVG_NS}:path"),
        format!("attr:77:d:{d}"),
        "attr:77:fill:none".to_string(),
        "attr:77:stroke-linecap:round".to_string(),
        "attr:77:stroke-linejoin:round".to_string(),
        "append:3:77".to_string(),
    ]
}

#[test]
fn unit_viewbox_first_verbatim() {
    // D1: the viewBox leg comes FIRST; the value rides VERBATIM.
    let log = RefCell::new(Vec::<String>::new());
    run(Some("0 0 100 50"), &["M1 2"], &log);
    let legs = log.borrow();
    assert_eq!(legs[0], "attr:3:viewBox:0 0 100 50");
    assert_eq!(legs.len(), 7);
}

#[test]
fn unit_per_path_block_order() {
    // D2: the per-path SIX-leg block in source order, ×2 paths = 13 legs.
    let log = RefCell::new(Vec::<String>::new());
    run(Some("vb"), &["a", "b"], &log);
    let legs = log.borrow();
    assert_eq!(legs.len(), 13);
    assert_eq!(legs[1..7], *per_path_reference("a"));
    assert_eq!(legs[7..13], *per_path_reference("b"));
}

#[test]
fn unit_namespace_verbatim() {
    // D3: the SVG namespace URI + «path» tag VERBATIM.
    let log = RefCell::new(Vec::<String>::new());
    run(Some("vb"), &["x"], &log);
    assert_eq!(
        log.borrow()[1],
        format!("ns:{SVG_NS}:path"),
        "the namespace URI is VERBATIM"
    );
}

#[test]
fn unit_attribute_literals_verbatim() {
    // D4: the THREE attribute literals VERBATIM (fill/linecap/linejoin).
    let log = RefCell::new(Vec::<String>::new());
    run(Some("vb"), &["x"], &log);
    let legs = log.borrow();
    assert_eq!(legs[3], "attr:77:fill:none");
    assert_eq!(legs[4], "attr:77:stroke-linecap:round");
    assert_eq!(legs[5], "attr:77:stroke-linejoin:round");
}

#[test]
fn unit_null_viewbox_coercion() {
    // D5: the null viewBox → the «null» STRING (the DOM ToString of
    // null; the port-side coercion — NEVER fabricated differently).
    let log = RefCell::new(Vec::<String>::new());
    run(None, &["x"], &log);
    assert_eq!(log.borrow()[0], "attr:3:viewBox:null");
}

#[test]
fn unit_empty_paths_viewbox_only() {
    // D6: the empty paths → the viewBox leg ONLY.
    let log = RefCell::new(Vec::<String>::new());
    run(Some("vb"), &[], &log);
    assert_eq!(*log.borrow(), vec!["attr:3:viewBox:vb".to_string()]);
}

#[test]
fn purity_1000_fold() {
    // Purity x1000: the leg count + the per-path fold match the
    // independent reference over the spread — stable answers, no drift.
    for i in 0..1000 {
        let count = i % 4;
        let paths: Vec<String> = (0..count).map(|k| format!("d{k}")).collect();
        let path_refs: Vec<&str> = paths.iter().map(String::as_str).collect();
        let view_box: Option<&str> = if i % 3 == 0 {
            None
        } else {
            Some(match i % 2 {
                0 => "vb even",
                _ => "vb odd",
            })
        };
        let log = RefCell::new(Vec::<String>::new());
        run(view_box, &path_refs, &log);
        let mut expected = vec![format!("attr:3:viewBox:{}", view_box.unwrap_or("null"))];
        for p in &paths {
            expected.extend(per_path_reference(p));
        }
        assert_eq!(*log.borrow(), expected, "case {i}");
    }
}
