// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `initSignature()` —
// `src/zen/boosts/ZenBoostShareDialog.mjs:369` (Q0434 — size 10, SYNC):
// the THREE registrations in order (mouseup on DOC; mousedown/mousemove on
// SVG); the THREE event literals VERBATIM; the rAF schedule leg precedes
// the callback body; the viewBox template «0 0 ${w} ${h}» VERBATIM. Pins
// from probe b255_probe.js I1–I7 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::init_signature;
use std::cell::RefCell;
use std::rc::Rc;

/// The harness — the leg recorder + the stored bodies (the host runs them
/// later — the rAF/listener deferral). The recorder is an Rc so the
/// 'static body closures (the boxed listener/rAF bodies) can own a clone.
struct Harness {
    order: Rc<RefCell<Vec<String>>>,
    mouseup_body: RefCell<Option<Box<dyn FnOnce() + 'static>>>,
    svg_bodies: RefCell<Vec<(String, Box<dyn FnOnce(u64) + 'static>)>>,
    raf_body: RefCell<Option<Box<dyn FnOnce() + 'static>>>,
}

impl Harness {
    fn new() -> Self {
        Self {
            order: Rc::new(RefCell::new(Vec::new())),
            mouseup_body: RefCell::new(None),
            svg_bodies: RefCell::new(Vec::new()),
            raf_body: RefCell::new(None),
        }
    }

    fn init(&self, svg: u64, doc: u64) {
        init_signature(
            svg,
            doc,
            {
                let order = Rc::clone(&self.order);
                move || order.borrow_mut().push("mouseUp-body".to_string())
            },
            {
                let order = Rc::clone(&self.order);
                move |event| order.borrow_mut().push(format!("mouseDown-body:{event}"))
            },
            {
                let order = Rc::clone(&self.order);
                move |event| order.borrow_mut().push(format!("mouseMove-body:{event}"))
            },
            |handle, ev, body| {
                self.order.borrow_mut().push(format!("reg:{handle}:{ev}"));
                *self.mouseup_body.borrow_mut() = Some(body);
            },
            |handle, ev, body| {
                self.order.borrow_mut().push(format!("reg:{handle}:{ev}"));
                self.svg_bodies.borrow_mut().push((ev.to_string(), body));
            },
            |body| *self.raf_body.borrow_mut() = Some(body),
            |_| (800.0, 600.0),
            {
                let order = Rc::clone(&self.order);
                move |handle, value| order.borrow_mut().push(format!("viewBox:{handle}:{value}"))
            },
        );
    }

    fn run_raf(&self) {
        let body = self.raf_body.borrow_mut().take();
        let body = body.expect("rAF body stored");
        body();
    }

    fn run_mouseup(&self) {
        let body = self.mouseup_body.borrow_mut().take();
        let body = body.expect("mouseup body stored");
        body();
    }

    fn run_svg_bodies(&self, event: u64) {
        let bodies: Vec<(String, Box<dyn FnOnce(u64) + 'static>)> =
            std::mem::take(&mut *self.svg_bodies.borrow_mut());
        for (_ev, body) in bodies {
            body(event);
        }
    }
}

#[test]
fn unit_leg_order() {
    // I1: the four-leg order — the THREE registrations then the rAF
    // schedule (the callback body runs LATER — the host defers it).
    let h = Harness::new();
    h.init(7, 3);
    assert_eq!(
        *h.order.borrow(),
        vec![
            "reg:3:mouseup".to_string(),
            "reg:7:mousedown".to_string(),
            "reg:7:mousemove".to_string(),
        ]
    );
}

#[test]
fn unit_mouseup_target_doc() {
    // I2: the mouseup rides on DOC — the svg handle differs (the target
    // witness).
    let h = Harness::new();
    h.init(7, 3);
    assert_eq!(h.order.borrow()[0], "reg:3:mouseup");
}

#[test]
fn unit_literals_verbatim() {
    // I3: the THREE event literals VERBATIM port-side — the exact bytes.
    let h = Harness::new();
    h.init(7, 3);
    let order = h.order.borrow();
    assert!(order[0].ends_with(":mouseup"));
    assert!(order[1].ends_with(":mousedown"));
    assert!(order[2].ends_with(":mousemove"));
}

#[test]
fn unit_svg_target_mousedown_mousemove() {
    // I6: the mousedown/mousemove ride on SVG (the second target).
    let h = Harness::new();
    h.init(7, 3);
    assert_eq!(h.order.borrow()[1], "reg:7:mousedown");
    assert_eq!(h.order.borrow()[2], "reg:7:mousemove");
}

#[test]
fn unit_viewbox_template_verbatim() {
    // I4: the viewBox template «0 0 ${w} ${h}» VERBATIM — the rAF body
    // runs the rect read + the attribute write (the host defers it).
    let h = Harness::new();
    h.init(7, 3);
    h.run_raf();
    assert_eq!(h.order.borrow().last().unwrap(), "viewBox:7:0 0 800 600");
}

#[test]
fn unit_raf_scheduled_before_body() {
    // I5: the rAF schedule leg precedes the callback body (the deferral
    // witness — the body is stored, not run).
    let h = Harness::new();
    h.init(7, 3);
    assert!(h.raf_body.borrow().is_some());
    assert!(!h.order.borrow().iter().any(|l| l.starts_with("viewBox")));
    h.run_raf();
    assert!(h.order.borrow().iter().any(|l| l.starts_with("viewBox")));
}

#[test]
fn unit_mouseup_body_passthrough() {
    // I3b: the mouseup body is the NO-ARG passthrough — running the stored
    // box invokes the signatureMouseUp wiring (the Q0437 DONE port).
    let h = Harness::new();
    h.init(7, 3);
    h.run_mouseup();
    assert!(h.order.borrow().contains(&"mouseUp-body".to_string()));
}

#[test]
fn unit_event_passthrough() {
    // I4b: the mousedown/mousemove bodies pass the EVENT handle through
    // (the Q0436/Q0438 queued-method seams).
    let h = Harness::new();
    h.init(7, 3);
    h.run_svg_bodies(55);
    let order = h.order.borrow();
    assert!(order.contains(&"mouseDown-body:55".to_string()));
    assert!(order.contains(&"mouseMove-body:55".to_string()));
}

#[test]
fn purity_1000_handle_matrix() {
    // Purity x1000: the targets + the literals + the template match the
    // independent reference over the spread — stable answers, no drift.
    for i in 0..1000 {
        let svg = (i % 97) as u64;
        let doc = (i % 89) as u64;
        let h = Harness::new();
        h.init(svg, doc);
        assert_eq!(
            h.order.borrow()[0],
            format!("reg:{doc}:mouseup"),
            "case {i}"
        );
        assert_eq!(
            h.order.borrow()[1],
            format!("reg:{svg}:mousedown"),
            "case {i}"
        );
        assert_eq!(
            h.order.borrow()[2],
            format!("reg:{svg}:mousemove"),
            "case {i}"
        );
        h.run_raf();
        let expect = format!("viewBox:{svg}:0 0 800 600");
        assert_eq!(
            h.order.borrow().last().unwrap().as_str(),
            expect,
            "case {i}"
        );
    }
}
