// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `initialize_elements` —
// `src/zen/boosts/ZenSelectorComponent.sys.mjs:89` (Q0575 — size
// 46, SYNC): the FIVE getElementById lookups INTERLEAVED with the
// FIVE addEventListener registrations (3 click via B252 bind seams;
// 2 inline arrow bodies PORT-OWNED — the B150/B069/B159 precedent
// chain). Pins from probe b277_probe.js M1-M11 (Node v24
// host-language reimplementation; NOT original-code runs). The
// CHAIN-WITNESS test fires the captured mousemove box with the
// REAL update_highlight (Q0583) + update_path_text_field (Q0586)
// ports wired into the body seams (the B275/B276 D6 pattern).
// NAME COLLISION: the flat boosts-level `initialize_elements` is
// carried by zap_dissolve (Q0629, B271) — the FULL module path
// import below (the B245/B273/B277 pattern). Citation:
// ZenSelectorComponent.sys.mjs:89 — the queue row Q0575 (exact
// line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::boosts::selector_ops::{
    initialize_elements, update_highlight, update_path_text_field,
};

// The scenario — the read-only geometry (the boxed bodies carry
// 'static COPIES — the B149/B148 boxed-closure lesson).
#[derive(Debug, Clone)]
struct Scen {
    rect_left: f64,
    rect_width: f64,
    client_x: f64,
}

impl Scen {
    fn happy() -> Self {
        Scen {
            rect_left: 100.0,
            rect_width: 200.0,
            client_x: 150.0,
        }
    }
}

/// The stored listener boxes (the host fires them — the B159
/// Stored pattern).
struct Stored {
    mousemove: Option<Box<dyn FnMut(u64)>>,
    mouseout: Option<Box<dyn FnMut(u64)>>,
}

/// The wiring run — one Rc clone per seam (the standard harness
/// pattern — the B159 run). The index cell rides OUTSIDE (the
/// tests read the written value back).
fn run(
    s: &Scen,
    index: &Rc<RefCell<f64>>,
    log: &Rc<RefCell<Vec<String>>>,
    stored: &Rc<RefCell<Stored>>,
) -> (u64, u64, u64, u64, u64) {
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    let l3 = Rc::clone(log);
    let l4 = Rc::clone(log);
    let l5 = Rc::clone(log);
    let l6 = Rc::clone(log);
    let l7 = Rc::clone(log);
    let l8 = Rc::clone(log);
    let l9a = Rc::clone(log);
    let l10a = Rc::clone(log);
    let l10b = Rc::clone(log);
    let ic1 = Rc::clone(index);
    let ic2 = Rc::clone(index);
    let ic3 = Rc::clone(index);
    let rect_left = s.rect_left;
    let rect_width = s.rect_width;
    let client_x = s.client_x;
    let st_mm = Rc::clone(stored);
    let st_mo = Rc::clone(stored);
    initialize_elements(
        move |id| {
            l1.borrow_mut().push(format!("lookup:{id}"));
            match id {
                "hover-div" => 11,
                "select-component" => 22,
                "select-cancel" => 33,
                "select-this" => 44,
                "select-related" => 55,
                _ => {
                    l1.borrow_mut().push(format!("lookup-UNEXPECTED:{id}"));
                    55
                }
            }
        },
        move || {
            l2.borrow_mut().push("bind:cancel".to_string());
            701
        },
        move || {
            l3.borrow_mut().push("bind:handle".to_string());
            702
        },
        move |el, ev, handler| {
            l4.borrow_mut().push(format!("add:{el}:{ev}:{handler}"));
        },
        move |el, ev, body| {
            l5.borrow_mut().push(format!("add-boxed:{el}:{ev}"));
            match ev {
                "mousemove" => st_mm.borrow_mut().mousemove = Some(body),
                "mouseout" => st_mo.borrow_mut().mouseout = Some(body),
                _ => l5.borrow_mut().push(format!("add-boxed-UNEXPECTED:{ev}")),
            }
        },
        // — the mousemove body seams —
        move |_event| (rect_left, 0.0, rect_width, 0.0),
        move |_event| client_x,
        move |_event, value| {
            l6.borrow_mut().push(format!("target-style:{value}"));
        },
        move || *ic1.borrow(),
        move |v| *ic2.borrow_mut() = v,
        move || l7.borrow_mut().push("update-highlight".to_string()),
        move || {
            l8.borrow_mut().push("update-path-text-field".to_string());
        },
        // — the mouseout body seams (the Q25 duplication) —
        move |_event, prop| {
            l9a.borrow_mut().push(format!("remove-prop:{prop}"));
        },
        move |v| *ic3.borrow_mut() = v,
        move || l10a.borrow_mut().push("update-highlight".to_string()),
        move || {
            l10b.borrow_mut().push("update-path-text-field".to_string());
        },
    )
}

fn fire_mousemove(stored: &Rc<RefCell<Stored>>) {
    let mut callback = stored
        .borrow_mut()
        .mousemove
        .take()
        .expect("mousemove body captured");
    callback(999);
}

fn fire_mouseout(stored: &Rc<RefCell<Stored>>) {
    let mut callback = stored
        .borrow_mut()
        .mouseout
        .take()
        .expect("mouseout body captured");
    callback(999);
}

// M1 wiring: the FULL leg order — FIVE lookups (the ids VERBATIM)
// + the interleaved binds + the FIVE registrations + the
// five-handle written-state return (the B251 convention).
#[test]
fn init_wiring_order() {
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let stored = Rc::new(RefCell::new(Stored {
        mousemove: None,
        mouseout: None,
    }));
    let index = Rc::new(RefCell::new(0.0f64));
    let ret = run(&Scen::happy(), &index, &log, &stored);
    assert_eq!(
        *log.borrow(),
        vec![
            "lookup:hover-div",
            "lookup:select-component",
            "lookup:select-cancel",
            "bind:cancel",
            "add:33:click:701",
            "lookup:select-this",
            "bind:handle",
            "add:44:click:702",
            "lookup:select-related",
            "bind:handle",
            "add:55:click:702",
            "add-boxed:55:mousemove",
            "add-boxed:55:mouseout",
        ]
    );
    assert_eq!(ret, (11, 22, 33, 44, 55), "the written-state return");
}

// M2: the lookup count — EXACTLY FIVE (the ids VERBATIM PORT-SIDE,
// witnessed inside M1).
#[test]
fn init_lookup_count() {
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let stored = Rc::new(RefCell::new(Stored {
        mousemove: None,
        mouseout: None,
    }));
    let index = Rc::new(RefCell::new(0.0f64));
    run(&Scen::happy(), &index, &log, &stored);
    assert_eq!(
        log.borrow()
            .iter()
            .filter(|l| l.starts_with("lookup:"))
            .count(),
        5,
        "FIVE lookups, EXACTLY"
    );
}

// M3 bind order: bind:cancel BEFORE its registration; the TWO
// handleSelect binds INTERLEAVED with the registrations (the
// source order — each bind precedes its own registration).
#[test]
fn init_bind_order() {
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let stored = Rc::new(RefCell::new(Stored {
        mousemove: None,
        mouseout: None,
    }));
    let index = Rc::new(RefCell::new(0.0f64));
    run(&Scen::happy(), &index, &log, &stored);
    let legs = log.borrow();
    let bind_cancel_idx = legs
        .iter()
        .position(|l| l == "bind:cancel")
        .expect("bind:cancel");
    let add_cancel_idx = legs
        .iter()
        .position(|l| l == "add:33:click:701")
        .expect("add:33:click:701");
    assert!(bind_cancel_idx < add_cancel_idx, "the bind rides FIRST");
    assert_eq!(
        legs.iter().filter(|l| *l == "bind:handle").count(),
        2,
        "the handleSelect bind rides TWICE (TWO separate .bind() objects)"
    );
}

// M4 mousemove happy: value = (150-100)/200 = 0.25 — the style
// leg "--related-elements-value: 25%;" + the index round(2) = 2 —
// the guard 0 != 2 PASSES — BOTH legs ride.
#[test]
fn init_mousemove_happy() {
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let stored = Rc::new(RefCell::new(Stored {
        mousemove: None,
        mouseout: None,
    }));
    let index = Rc::new(RefCell::new(0.0f64));
    run(&Scen::happy(), &index, &log, &stored);
    fire_mousemove(&stored);
    assert_eq!(
        &log.borrow()[13..],
        &[
            "target-style:--related-elements-value: 25%;",
            "update-highlight",
            "update-path-text-field",
        ]
    );
    assert_eq!(*index.borrow(), 2.0, "the index written back");
}

// M5 clamp MAX: clientX=500 — value = (500-100)/200 = 2 — the
// nesting Math.max(0, Math.min(1, 2)) = 1 — the style "100%";
// index round(8) = 8 — the guard 0 != 8 rides.
#[test]
fn init_mousemove_clamp_max() {
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let stored = Rc::new(RefCell::new(Stored {
        mousemove: None,
        mouseout: None,
    }));
    let index = Rc::new(RefCell::new(0.0f64));
    let sc = Scen {
        client_x: 500.0,
        ..Scen::happy()
    };
    run(&sc, &index, &log, &stored);
    fire_mousemove(&stored);
    assert_eq!(
        log.borrow()[13],
        "target-style:--related-elements-value: 100%;"
    );
    assert_eq!(*index.borrow(), 8.0);
}

// M5c clamp MIN: clientX=-100 — value = (-100-100)/200 = -1 — the
// nesting Math.max(0, Math.min(1, -1)) = 0 — the style "0%";
// index round(0) = 0 — the guard 0 != 0 FALSE — NO legs.
#[test]
fn init_mousemove_clamp_min() {
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let stored = Rc::new(RefCell::new(Stored {
        mousemove: None,
        mouseout: None,
    }));
    let index = Rc::new(RefCell::new(0.0f64));
    let sc = Scen {
        client_x: -100.0,
        ..Scen::happy()
    };
    run(&sc, &index, &log, &stored);
    fire_mousemove(&stored);
    assert_eq!(
        log.borrow()[13],
        "target-style:--related-elements-value: 0%;"
    );
    assert_eq!(log.borrow().len(), 14, "the guard FALSE — NO legs");
    assert_eq!(*index.borrow(), 0.0);
}

// M6 NaN degenerate: rectWidth=0, clientX=rectLeft — value = 0/0 =
// NaN — the js_min/js_max cascades propagate NaN — the style
// renders "NaN%"; round(NaN) = NaN; the guard 0 != NaN is TRUE —
// the legs RIDE (the loose != semantics — the same in Rust f64).
#[test]
fn init_mousemove_nan_degenerate() {
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let stored = Rc::new(RefCell::new(Stored {
        mousemove: None,
        mouseout: None,
    }));
    let index = Rc::new(RefCell::new(0.0f64));
    let sc = Scen {
        rect_width: 0.0,
        client_x: 100.0,
        ..Scen::happy()
    };
    run(&sc, &index, &log, &stored);
    fire_mousemove(&stored);
    assert_eq!(
        log.borrow()[13],
        "target-style:--related-elements-value: NaN%;"
    );
    assert_eq!(
        &log.borrow()[14..],
        &["update-highlight", "update-path-text-field"],
        "NaN != NaN is TRUE — the legs ride"
    );
    assert!(index.borrow().is_nan(), "the index is NaN");
}

// M7 target-vs-currentTarget: the mousemove style write rides
// e.TARGET; the mouseout removeProperty rides e.CURRENT-TARGET —
// the sources are NOT unified (the quirk).
#[test]
fn init_target_vs_current_target() {
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let stored = Rc::new(RefCell::new(Stored {
        mousemove: None,
        mouseout: None,
    }));
    let index = Rc::new(RefCell::new(0.0f64));
    run(&Scen::happy(), &index, &log, &stored);
    fire_mousemove(&stored);
    fire_mouseout(&stored);
    let legs = log.borrow();
    assert!(
        legs.iter()
            .any(|l| l == "target-style:--related-elements-value: 25%;"),
        "the style write rides e.TARGET"
    );
    assert!(
        legs.iter()
            .any(|l| l == "remove-prop:--related-elements-value"),
        "the removeProperty rides e.CURRENT-TARGET (the literal VERBATIM)"
    );
}

// M8 mouseout body: removeProperty + the index reset to 0
// UNCONDITIONAL + both legs UNCONDITIONAL (no guard — even when
// the index is already 0; contrast the mousemove guard).
#[test]
fn init_mouseout_unconditional() {
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let stored = Rc::new(RefCell::new(Stored {
        mousemove: None,
        mouseout: None,
    }));
    let index = Rc::new(RefCell::new(5.0f64));
    run(&Scen::happy(), &index, &log, &stored);
    fire_mouseout(&stored);
    assert_eq!(
        &log.borrow()[13..],
        &[
            "remove-prop:--related-elements-value",
            "update-highlight",
            "update-path-text-field",
        ]
    );
    assert_eq!(*index.borrow(), 0.0, "the index reset UNCONDITIONAL");
}

// M9 guard FALSE: the index starts at 2 — value 0.25 — round(2) =
// 2 — 2 != 2 FALSE — NO highlight/path legs (only the style rides);
// the index UNCHANGED.
#[test]
fn init_guard_false_silent() {
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let stored = Rc::new(RefCell::new(Stored {
        mousemove: None,
        mouseout: None,
    }));
    let index = Rc::new(RefCell::new(2.0f64));
    run(&Scen::happy(), &index, &log, &stored);
    fire_mousemove(&stored);
    assert_eq!(
        &log.borrow()[13..],
        &["target-style:--related-elements-value: 25%;"],
        "the guard FALSE — NO legs"
    );
    assert_eq!(*index.borrow(), 2.0, "the index UNCHANGED");
}

// M11 fractional arithmetic: clientX=125, rectWidth=300 — value =
// 25/300 — the style string "8.333333333333332%" (the shortest
// round-trip string — the Rust Display mirror); index round(0.666)
// = 1 — the guard 0 != 1 rides.
#[test]
fn init_fractional_style() {
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let stored = Rc::new(RefCell::new(Stored {
        mousemove: None,
        mouseout: None,
    }));
    let index = Rc::new(RefCell::new(0.0f64));
    let sc = Scen {
        rect_width: 300.0,
        client_x: 125.0,
        ..Scen::happy()
    };
    run(&sc, &index, &log, &stored);
    fire_mousemove(&stored);
    assert_eq!(
        log.borrow()[13],
        "target-style:--related-elements-value: 8.333333333333332%;"
    );
    assert_eq!(*index.borrow(), 1.0);
}

// CHAIN-WITNESS (the B275/B276 D6 pattern): the captured mousemove
// box FIRED with the REAL update_highlight (Q0583) +
// update_path_text_field (Q0586) ports wired into the body seams.
// Sub-run 1: the guard PASSES (the index 0 — new 2) — the REAL
// ports' legs ride INSIDE the body. Sub-run 2: the guard FAILS
// (the index 2 — new 2) — the REAL ports are SILENT (no legs).
#[test]
fn init_chain_witness_real_ports() {
    // Sub-run 1: the guard PASSES.
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let stored = Rc::new(RefCell::new(Stored {
        mousemove: None,
        mouseout: None,
    }));
    let index = Rc::new(RefCell::new(0.0f64));
    let l1 = Rc::clone(&log);
    let l2 = Rc::clone(&log);
    let l3 = Rc::clone(&log);
    let l4 = Rc::clone(&log);
    let l5 = Rc::clone(&log);
    let l6 = Rc::clone(&log);
    let l7 = Rc::clone(&log);
    let l8 = Rc::clone(&log);
    let l9a = Rc::clone(&log);
    let l9b = Rc::clone(&log);
    let l9c = Rc::clone(&log);
    let ic1 = Rc::clone(&index);
    let ic2 = Rc::clone(&index);
    let ic3 = Rc::clone(&index);
    let st_mm = Rc::clone(&stored);
    let st_mo = Rc::clone(&stored);
    initialize_elements(
        move |id| {
            l1.borrow_mut().push(format!("lookup:{id}"));
            match id {
                "hover-div" => 11,
                "select-component" => 22,
                "select-cancel" => 33,
                "select-this" => 44,
                "select-related" => 55,
                _ => {
                    l1.borrow_mut().push(format!("lookup-UNEXPECTED:{id}"));
                    55
                }
            }
        },
        move || {
            l2.borrow_mut().push("bind:cancel".to_string());
            701
        },
        move || {
            l3.borrow_mut().push("bind:handle".to_string());
            702
        },
        move |el, ev, handler| {
            l4.borrow_mut().push(format!("add:{el}:{ev}:{handler}"));
        },
        move |el, ev, body| {
            l5.borrow_mut().push(format!("add-boxed:{el}:{ev}"));
            match ev {
                "mousemove" => st_mm.borrow_mut().mousemove = Some(body),
                "mouseout" => st_mo.borrow_mut().mouseout = Some(body),
                _ => l5.borrow_mut().push(format!("add-boxed-UNEXPECTED:{ev}")),
            }
        },
        move |_event| (100.0, 0.0, 200.0, 0.0),
        move |_event| 150.0,
        move |_event, value| {
            l6.borrow_mut().push(format!("target-style:{value}"));
        },
        move || *ic1.borrow(),
        move |v| *ic2.borrow_mut() = v,
        // The REAL Q0583 update_highlight port — wired with the
        // witness legs (the remove — get — show chain).
        move || {
            update_highlight(
                || l7.borrow_mut().push("REAL-uh-remove".to_string()),
                || {
                    l7.borrow_mut().push("REAL-uh-get".to_string());
                    vec![1u64, 2u64]
                },
                |sel| {
                    l7.borrow_mut().push(format!("REAL-uh-show:{sel:?}"));
                },
            );
        },
        // The REAL Q0586 update_path_text_field port — wired with
        // the witness legs (the selection + the path + the preview).
        move || {
            update_path_text_field(
                || {
                    l8.borrow_mut().push("REAL-uptf-get-selection".to_string());
                    vec![1u64, 2u64]
                },
                || {
                    l8.borrow_mut()
                        .push("REAL-uptf-get-selection-path".to_string());
                    Some("/zen/div".to_string())
                },
                |id| {
                    l8.borrow_mut().push(format!("REAL-uptf-get-element:{id}"));
                    88
                },
                |_el, html| {
                    l8.borrow_mut().push(format!("REAL-uptf-set-html:{html}"));
                },
            );
        },
        move |_event, prop| {
            l9a.borrow_mut().push(format!("remove-prop:{prop}"));
        },
        move |v| *ic3.borrow_mut() = v,
        move || {
            l9b.borrow_mut()
                .push("UNEXPECTED-mouseout-highlight".to_string())
        },
        move || {
            l9c.borrow_mut()
                .push("UNEXPECTED-mouseout-path-text-field".to_string());
        },
    );
    fire_mousemove(&stored);
    assert_eq!(
        *log.borrow(),
        vec![
            // The wiring legs (M1).
            "lookup:hover-div",
            "lookup:select-component",
            "lookup:select-cancel",
            "bind:cancel",
            "add:33:click:701",
            "lookup:select-this",
            "bind:handle",
            "add:44:click:702",
            "lookup:select-related",
            "bind:handle",
            "add:55:click:702",
            "add-boxed:55:mousemove",
            "add-boxed:55:mouseout",
            // The body: the style leg FIRST.
            "target-style:--related-elements-value: 25%;",
            // The REAL Q0583 legs (remove — get — show).
            "REAL-uh-remove",
            "REAL-uh-get",
            "REAL-uh-show:[1, 2]",
            // The REAL Q0586 legs (the selection — the path — the
            // preview — the setHTML; the path_text "<b>[2]</b> /zen/div").
            "REAL-uptf-get-selection",
            "REAL-uptf-get-selection-path",
            "REAL-uptf-get-element:selector-element-preview-text",
            "REAL-uptf-set-html:<b>[2]</b> /zen/div",
        ],
        "the REAL ports' legs ride through the captured mousemove body"
    );

    // Sub-run 2: the guard FAILS (the index 2 — new 2) — the REAL
    // ports are SILENT (only the style leg rides).
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let stored = Rc::new(RefCell::new(Stored {
        mousemove: None,
        mouseout: None,
    }));
    let index = Rc::new(RefCell::new(2.0f64));
    let l1 = Rc::clone(&log);
    let l2 = Rc::clone(&log);
    let l3 = Rc::clone(&log);
    let l4 = Rc::clone(&log);
    let l5 = Rc::clone(&log);
    let l6 = Rc::clone(&log);
    let l7 = Rc::clone(&log);
    let l8 = Rc::clone(&log);
    let l9a = Rc::clone(&log);
    let l9b = Rc::clone(&log);
    let l9c = Rc::clone(&log);
    let ic1 = Rc::clone(&index);
    let ic2 = Rc::clone(&index);
    let ic3 = Rc::clone(&index);
    let st_mm = Rc::clone(&stored);
    let st_mo = Rc::clone(&stored);
    initialize_elements(
        move |id| {
            l1.borrow_mut().push(format!("lookup:{id}"));
            11
        },
        move || {
            l2.borrow_mut().push("bind:cancel".to_string());
            701
        },
        move || {
            l3.borrow_mut().push("bind:handle".to_string());
            702
        },
        move |el, ev, handler| {
            l4.borrow_mut().push(format!("add:{el}:{ev}:{handler}"));
        },
        move |el, ev, body| {
            l5.borrow_mut().push(format!("add-boxed:{el}:{ev}"));
            match ev {
                "mousemove" => st_mm.borrow_mut().mousemove = Some(body),
                "mouseout" => st_mo.borrow_mut().mouseout = Some(body),
                _ => l5.borrow_mut().push(format!("add-boxed-UNEXPECTED:{ev}")),
            }
        },
        move |_event| (100.0, 0.0, 200.0, 0.0),
        move |_event| 150.0,
        move |_event, value| {
            l6.borrow_mut().push(format!("target-style:{value}"));
        },
        move || *ic1.borrow(),
        move |v| *ic2.borrow_mut() = v,
        move || l7.borrow_mut().push("UNEXPECTED-uh".to_string()),
        move || l8.borrow_mut().push("UNEXPECTED-uptf".to_string()),
        move |_event, prop| {
            l9a.borrow_mut().push(format!("remove-prop:{prop}"));
        },
        move |v| *ic3.borrow_mut() = v,
        move || {
            l9b.borrow_mut()
                .push("UNEXPECTED-mouseout-highlight".to_string())
        },
        move || {
            l9c.borrow_mut()
                .push("UNEXPECTED-mouseout-path-text-field".to_string());
        },
    );
    fire_mousemove(&stored);
    assert_eq!(
        &log.borrow()[13..],
        &["target-style:--related-elements-value: 25%;"],
        "the guard FAILS — the REAL ports SILENT (no UNEXPECTED legs)"
    );
}

// M10 purity: identical input twice — identical wiring legs; x1000
// runs (the convention).
#[test]
fn init_purity_1000_calls() {
    let first = Rc::new(RefCell::new(Vec::<String>::new()));
    let stored = Rc::new(RefCell::new(Stored {
        mousemove: None,
        mouseout: None,
    }));
    let index = Rc::new(RefCell::new(0.0f64));
    run(&Scen::happy(), &index, &first, &stored);
    let expected = first.borrow().clone();
    for _ in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::<String>::new()));
        let stored2 = Rc::new(RefCell::new(Stored {
            mousemove: None,
            mouseout: None,
        }));
        let index2 = Rc::new(RefCell::new(0.0f64));
        run(&Scen::happy(), &index2, &log, &stored2);
        assert_eq!(*log.borrow(), expected, "purity violated");
    }
}
