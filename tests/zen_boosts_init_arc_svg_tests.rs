// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `init_arc_svg` —
// `src/zen/boosts/ZenBoostsEditor.mjs:1183` (Q0498 — size 49, SYNC,
// dom-flag, seam:initArcSVG — the B278 §9 registry line CLOSED by
// this batch): the arc-SVG tree builder inside the
// «.zen-boost-color-picker-gradient» container. Pins from probe
// b279_probe.js B1-B10 (Node v24 host-language reimplementation; NOT
// original-code runs). The CHAIN-WITNESS test runs the REAL
// init_arc_svg + the REAL update_arc_fill (Q0496, B278 DONE) — the
// created structure is EXACTLY what the updater queries (the ids
// «arc-gradient»/«ag-stop1»/«ag-stop2» + the class «arc-fill» match
// VERBATIM across both ports). Citation: ZenBoostsEditor.mjs:1183 —
// the queue row Q0498 (exact line, no ranges).
use std::cell::RefCell;

use rewritten_rust::zen::boosts::editor_ops::{init_arc_svg, update_arc_fill};

/// The namespace literal (VERBATIM — pinned inside the create legs).
const NS: &str = "http://www.w3.org/2000/svg";

/// The init run — the logging harness (handles: container=101,
/// svg=202, defs=303, grad=404, stop1=505, stop2=606, path=707 — the
/// stop counter rides the SECOND «stop» creation).
fn run_init(log: &RefCell<Vec<String>>, w: u64, h: u64) {
    let stop_count = RefCell::new(0u32);
    init_arc_svg(
        w,
        h,
        || {
            log.borrow_mut().push("query-container:101".to_string());
            101
        },
        |ns, tag| {
            let handle = handle_for(tag, &stop_count);
            log.borrow_mut().push(format!("create:{ns}|{tag}:{handle}"));
            handle
        },
        |el, cls| {
            log.borrow_mut().push(format!("class:{el}:{cls}"));
        },
        |el, attr, value| {
            log.borrow_mut().push(format!("attr:{el}:{attr}:{value}"));
        },
        |el, prop, value| {
            log.borrow_mut().push(format!("style:{el}:{prop}:{value}"));
        },
        |parent, child| {
            log.borrow_mut().push(format!("append:{parent}:{child}"));
        },
    );
}

/// The tag → handle map (the stop counter: the FIRST «stop» → 505,
/// the SECOND → 606 — the source creates TWO stops in order).
fn handle_for(tag: &str, stop_count: &RefCell<u32>) -> u64 {
    match tag {
        "svg" => 202,
        "defs" => 303,
        "linearGradient" => 404,
        "stop" => {
            let n = {
                let mut c = stop_count.borrow_mut();
                *c += 1;
                *c
            };
            if n == 1 {
                505
            } else {
                606
            }
        }
        "path" => 707,
        _ => {
            // The UNEXPECTED tag — 0 (the port creates only the five
            // known tags; an UNEXPECTED leg would surface via the
            // attr/class legs referencing handle 0).
            0
        }
    }
}

// B1 guard: clientWidth=0 — the query leg ONLY (the guard returns
// BEFORE any create — the SILENT path).
#[test]
fn init_guard_width_zero() {
    let log = RefCell::new(Vec::<String>::new());
    run_init(&log, 0, 100);
    assert_eq!(*log.borrow(), vec!["query-container:101".to_string()]);
}

// B1b guard: clientHeight=0 — the SAME silent path.
#[test]
fn init_guard_height_zero() {
    let log = RefCell::new(Vec::<String>::new());
    run_init(&log, 200, 0);
    assert_eq!(*log.borrow(), vec!["query-container:101".to_string()]);
}

// B2 happy: the FULL leg order — 28 legs (1 query + 6 create +
// 2 class + 11 attr + 2 style + 6 append).
#[test]
fn init_happy_leg_order() {
    let log = RefCell::new(Vec::<String>::new());
    run_init(&log, 200, 100);
    let legs = log.borrow();
    assert_eq!(legs.len(), 28, "the FULL leg count");
    assert_eq!(
        &legs[..7],
        &[
            "query-container:101",
            "create:http://www.w3.org/2000/svg|svg:202",
            "class:202:zen-boost-color-picker-arc-svg",
            "attr:202:width:200",
            "attr:202:height:100",
            "attr:202:viewBox:0 0 200 100",
            "style:202:cssText:position:absolute; top:0; left:0; pointer-events:none; z-index:3;",
        ]
    );
    assert_eq!(
        &legs[26..],
        &["style:101:position:relative", "append:101:202",],
        "the container style rides BEFORE the final append"
    );
}

// B3 NS verbatim: the namespace literal rides in ALL SIX create legs.
#[test]
fn init_ns_verbatim() {
    let log = RefCell::new(Vec::<String>::new());
    run_init(&log, 200, 100);
    assert_eq!(
        log.borrow().iter().filter(|l| l.contains(NS)).count(),
        6,
        "the NS literal rides in ALL SIX createElementNS legs"
    );
}

// B4 ids/offsets VERBATIM: arc-gradient / ag-stop1 / ag-stop2 /
// "0%" / "100%" / url(#arc-gradient) / 0.65 / userSpaceOnUse.
#[test]
fn init_ids_verbatim() {
    let log = RefCell::new(Vec::<String>::new());
    run_init(&log, 200, 100);
    let legs = log.borrow();
    for expected in [
        "attr:404:id:arc-gradient",
        "attr:404:gradientUnits:userSpaceOnUse",
        "attr:505:id:ag-stop1",
        "attr:606:id:ag-stop2",
        "attr:505:offset:0%",
        "attr:606:offset:100%",
        "attr:707:fill:url(#arc-gradient)",
        "attr:707:opacity:0.65",
    ] {
        assert!(
            legs.iter().any(|l| l == expected),
            "the VERBATIM leg missing: {expected}"
        );
    }
}

// B5 cssText VERBATIM (the exact string — spaces and semicolons).
#[test]
fn init_csstext_verbatim() {
    let log = RefCell::new(Vec::<String>::new());
    run_init(&log, 200, 100);
    assert_eq!(
        log.borrow()[6],
        "style:202:cssText:position:absolute; top:0; left:0; pointer-events:none; z-index:3;"
    );
}

// B6 width/height/viewBox — the integers ride (String() coercion).
#[test]
fn init_dimensions() {
    let log = RefCell::new(Vec::<String>::new());
    run_init(&log, 320, 240);
    assert_eq!(log.borrow()[3], "attr:202:width:320");
    assert_eq!(log.borrow()[4], "attr:202:height:240");
    assert_eq!(log.borrow()[5], "attr:202:viewBox:0 0 320 240");
}

// B7 append ORDER: (grad,stop1) (grad,stop2) (defs,grad) (svg,defs)
// (svg,arcFill) (container,svg) — the tree build order (:1217-1230).
#[test]
fn init_append_order() {
    let log = RefCell::new(Vec::<String>::new());
    run_init(&log, 200, 100);
    let appends: Vec<String> = log
        .borrow()
        .iter()
        .filter(|l| l.starts_with("append:"))
        .cloned()
        .collect();
    assert_eq!(
        appends,
        vec![
            "append:404:505",
            "append:404:606",
            "append:303:404",
            "append:202:303",
            "append:202:707",
            "append:101:202",
        ]
    );
}

// CHAIN-WITNESS (the B275/B276/B278 D6 pattern — the §9 seam CLOSED
// by a REAL port): the REAL init_arc_svg (Q0498) builds the structure;
// the REAL update_arc_fill (Q0496, B278 DONE) then fills it — the
// queried ids «#arc-gradient»/«#ag-stop1»/«#ag-stop2» + «.arc-fill»
// resolve to the VERY handles init created (grad=404, stop1=505,
// stop2=606, path=707), and the d-path lands on the created
// .arc-fill element (707). The init_arc_svg seam of update_arc_fill
// would be the recursion path — UNEXPECTED here (svg is Some — the
// witness leg instead of a panic).
#[test]
fn init_chain_witness_real_update_arc_fill() {
    let log = RefCell::new(Vec::<String>::new());
    // Phase 1: the REAL init_arc_svg — the structure builder.
    run_init(&log, 200, 100);
    // Phase 2: the REAL update_arc_fill (the B278 A1 geometry:
    // cx=100, cy=100, radius=100, angle1=90, delta=90, dist=0.5 →
    // r=50, outerR=51, innerR=49, large=0).
    let svg_handle = 202u64;
    update_arc_fill(
        100.0,
        100.0,
        100.0,
        "hsl(90deg, 50%, 55%)",
        "hsl(180deg, 50%, 20%)",
        90.0,
        90.0,
        0.5,
        || {
            log.borrow_mut().push(format!("query-arc-svg:{svg_handle}"));
            Some(svg_handle)
        },
        || {
            log.borrow_mut().push("UNEXPECTED-init-arc-svg".to_string());
        },
        |_el, sel| {
            log.borrow_mut().push(format!("query:{sel}"));
            match sel {
                "#arc-gradient" => 404,
                "#ag-stop1" => 505,
                "#ag-stop2" => 606,
                ".arc-fill" => 707,
                _ => {
                    log.borrow_mut().push(format!("query-UNEXPECTED:{sel}"));
                    0
                }
            }
        },
        |el, attr, value| {
            log.borrow_mut()
                .push(format!("set-attr:{el}:{attr}:{value}"));
        },
    );
    let legs = log.borrow();
    assert_eq!(legs.len(), 28 + 12, "the FULL two-phase leg count");
    // Phase 2: the queried handles are the VERY ones init created.
    assert_eq!(
        &legs[28], "query-arc-svg:202",
        "the updater finds the svg init created"
    );
    assert_eq!(
        &legs[39],
        "set-attr:707:d:M 151 100 A 51 51 0 0 1 100 151 L 100 149 A 49 49 0 0 0 149 100 Z",
        "the d-path lands on the created .arc-fill element (707)"
    );
    assert!(
        !legs.iter().any(|l| l == "UNEXPECTED-init-arc-svg"),
        "the recursion path NEVER rides (svg is Some)"
    );
    assert!(
        !legs.iter().any(|l| l.starts_with("query-UNEXPECTED")),
        "every queried selector resolves (the ids match VERBATIM)"
    );
}

// B10 purity: identical input twice — identical legs; ×1000 runs
// (the convention).
#[test]
fn init_purity_1000_calls() {
    let first = RefCell::new(Vec::<String>::new());
    run_init(&first, 200, 100);
    let expected = first.borrow().clone();
    for _ in 0..1000 {
        let log = RefCell::new(Vec::<String>::new());
        run_init(&log, 200, 100);
        assert_eq!(*log.borrow(), expected, "purity violated");
    }
}
