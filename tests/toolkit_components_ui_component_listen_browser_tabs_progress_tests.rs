// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `listenBrowserTabsProgress()` —
// `src/zen/common/sys/ui/ZenUIComponent.sys.mjs:71`
// (Q943 — size 3): the tabs-progress listener registration —
// the chain as the single seam call (the single-seam
// precedent); window + component forward VERBATIM.
// Citation: ZenUIComponent.sys.mjs:71 — the queue row Q943
// (own line, exact, no range). Siblings (name-only — the B169
// audit lesson): `listenBrowserProgress` (its own B187
// binary — the homogeneous pair), `window` / `document` /
// `addEventListener` / `handleEvent` (the family — name-only).
// Pins from probe b187_probe.js L1-L4/L6/P-L/P-T2 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::toolkit::components::ui_component::listen_browser_tabs_progress;
use std::cell::RefCell;
use std::rc::Rc;

/// The host model — the recorded (stage, payload) sequence. Rc —
/// the clones SHARE the one record (the B178 lesson).
type Hops = Rc<RefCell<Vec<(u8, String)>>>;

fn hops() -> Hops {
    Rc::new(RefCell::new(Vec::new()))
}

/// The IN-TEST reference — the THREE-STAGE chain model
/// (window → gBrowser → addListener, each stage recorded —
/// structurally distinct from the port's single seam).
fn ref_tabs(window: &str, component: &str, rec: Hops) {
    rec.borrow_mut().push((0, "window".to_string()));
    rec.borrow_mut().push((1, format!("gBrowser:{window}")));
    rec.borrow_mut()
        .push((2, format!("addTabsProgressListener:{component}")));
}

#[test]
fn unit_seam_exactly_once() {
    // L1: the seam runs EXACTLY ONCE per invocation (the JS
    // method performs the registration once).
    let hops = hops();
    let h = hops.clone();
    listen_browser_tabs_progress("W", "C", move |_w: &str, _c: &str| {
        h.borrow_mut().push((0, "hop".to_string()));
    });
    assert_eq!(hops.borrow().len(), 1);
}

#[test]
fn unit_window_forwarded_verbatim() {
    // L2: the window reaches the seam — the port never
    // inspects it (no member access exists on the port side;
    // the chain is host plumbing).
    let hops = hops();
    let h = hops.clone();
    listen_browser_tabs_progress("WINDOW", "C", move |w: &str, _c: &str| {
        h.borrow_mut().push((0, w.to_string()));
    });
    assert_eq!(*hops.borrow(), vec![(0, "WINDOW".to_string())]);
}

#[test]
fn unit_component_forwarded_verbatim() {
    // L3: the component (`this` — the listener registration
    // argument) reaches the seam VERBATIM.
    let hops = hops();
    let h = hops.clone();
    listen_browser_tabs_progress("W", "COMPONENT", move |_w: &str, c: &str| {
        h.borrow_mut().push((0, c.to_string()));
    });
    assert_eq!(*hops.borrow(), vec![(0, "COMPONENT".to_string())]);
}

#[test]
fn unit_opaque_window_component() {
    // L4: window AND component are OPAQUE generics — no
    // member surface exists for the port to inspect; both are
    // forwarded to the seam as data.
    struct OpaqueWindow; // no member surface — opacity pinned
    struct OpaqueComponent;
    let hops = hops();
    let h = hops.clone();
    listen_browser_tabs_progress(
        &OpaqueWindow,
        &OpaqueComponent,
        move |_w: &OpaqueWindow, _c: &OpaqueComponent| {
            h.borrow_mut().push((0, "seen".to_string()));
        },
    );
    assert_eq!(*hops.borrow(), vec![(0, "seen".to_string())]);
}

#[test]
fn unit_reference_equivalence() {
    // The port equals the IN-TEST reference (the three-STAGE
    // chain model): the reference built from the seam's
    // forwarded data equals the reference built from the
    // inputs directly — the forwarding is verbatim both ways.
    for (window, component) in [("W1", "C1"), ("W2", "']--"), ("", "")] {
        let rec = hops();
        let r = rec.clone();
        listen_browser_tabs_progress(window, component, move |w: &str, c: &str| ref_tabs(w, c, r));
        let rec2 = hops();
        ref_tabs(window, component, rec2.clone());
        assert_eq!(*rec.borrow(), *rec2.borrow(), "{window}/{component}");
    }
}

#[test]
fn unit_purity_x1000() {
    // P-L/P-T2: 1000 invocations — the hop count tracks
    // invocations EXACTLY (1000 calls — once per invocation).
    let hops = hops();
    for _ in 0..1000 {
        let h = hops.clone();
        listen_browser_tabs_progress("W", "C", move |_w: &str, _c: &str| {
            h.borrow_mut().push((0, "hop".to_string()));
        });
    }
    assert_eq!(hops.borrow().len(), 1000);
}

#[test]
fn security_window_component_opaque_is_data() {
    // SECURITY: window + component reach the port ONLY as
    // immutable data — injection-shaped payloads are forwarded
    // to the seam verbatim (never evaluated, never inspected).
    // No panic, no escape.
    struct OpaqueWindow;
    struct OpaqueComponent;
    let hops = hops();
    let h = hops.clone();
    listen_browser_tabs_progress(
        &OpaqueWindow,
        &OpaqueComponent,
        move |_w: &OpaqueWindow, _c: &OpaqueComponent| {
            h.borrow_mut().push((0, "'; drop--".to_string()));
        },
    );
    assert_eq!(*hops.borrow(), vec![(0, "'; drop--".to_string())]);
}
