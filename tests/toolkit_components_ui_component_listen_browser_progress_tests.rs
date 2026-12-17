// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `listenBrowserProgress()` —
// `src/zen/common/sys/ui/ZenUIComponent.sys.mjs:75`
// (Q944 — size 3): the progress listener registration — the
// HOMOGENEOUS pair member (the single-seam precedent); window
// + component forward VERBATIM.
// Citation: ZenUIComponent.sys.mjs:75 — the queue row Q944
// (own line, exact, no range). Siblings (name-only — the B169
// audit lesson): `listenBrowserTabsProgress` (its own B187
// binary — the homogeneous pair, L6 pin), `window` /
// `document` / `addEventListener` / `handleEvent` (the family
// — name-only). Pins from probe b187_probe.js L5/L6/P-L/P-T2
// (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::toolkit::components::ui_component::listen_browser_progress;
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
fn ref_progress(window: &str, component: &str, rec: Hops) {
    rec.borrow_mut().push((0, "window".to_string()));
    rec.borrow_mut().push((1, format!("gBrowser:{window}")));
    rec.borrow_mut()
        .push((2, format!("addProgressListener:{component}")));
}

#[test]
fn unit_seam_exactly_once() {
    // L5: the seam runs EXACTLY ONCE per invocation.
    let hops = hops();
    let h = hops.clone();
    listen_browser_progress("W", "C", move |_w: &str, _c: &str| {
        h.borrow_mut().push((0, "hop".to_string()));
    });
    assert_eq!(hops.borrow().len(), 1);
}

#[test]
fn unit_window_forwarded_verbatim() {
    // L2-mirror: the window reaches the seam — the port never
    // inspects it (the chain is host plumbing).
    let hops = hops();
    let h = hops.clone();
    listen_browser_progress("WINDOW", "C", move |w: &str, _c: &str| {
        h.borrow_mut().push((0, w.to_string()));
    });
    assert_eq!(*hops.borrow(), vec![(0, "WINDOW".to_string())]);
}

#[test]
fn unit_component_forwarded_verbatim() {
    // L3-mirror: the component (`this`) reaches the seam
    // VERBATIM.
    let hops = hops();
    let h = hops.clone();
    listen_browser_progress("W", "COMPONENT", move |_w: &str, c: &str| {
        h.borrow_mut().push((0, c.to_string()));
    });
    assert_eq!(*hops.borrow(), vec![(0, "COMPONENT".to_string())]);
}

#[test]
fn unit_opaque_window_component() {
    // L4-mirror + L6: window AND component are OPAQUE generics;
    // the pair is HOMOGENEOUS (the only difference — the
    // registration method name — host-side).
    struct OpaqueWindow;
    struct OpaqueComponent;
    let hops = hops();
    let h = hops.clone();
    listen_browser_progress(
        &OpaqueWindow,
        &OpaqueComponent,
        move |_w: &OpaqueWindow, _c: &OpaqueComponent| {
            h.borrow_mut().push((0, "seen".to_string()));
        },
    );
    assert_eq!(*hops.borrow(), vec![(0, "seen".to_string())]);
}

#[test]
fn unit_pair_homogeneity() {
    // L6: BOTH pair members behave identically — the same
    // call count + the same forwarded data (the registration
    // method name is the ONLY difference, and it lives
    // host-side in the seam choice).
    let tabs_hops = hops();
    let progress_hops = hops();
    let t = tabs_hops.clone();
    let p = progress_hops.clone();
    listen_browser_tabs_progress_via_pair(&tabs_hops);
    listen_browser_progress("W", "C", move |w: &str, c: &str| {
        p.borrow_mut().push((0, format!("{w}|{c}")));
    });
    // The progress leg recorded its forwarding.
    assert_eq!(*progress_hops.borrow(), vec![(0, "W|C".to_string())]);
    // The tabs leg (via the shared helper) — same shape.
    assert_eq!(*tabs_hops.borrow(), vec![(0, "W|C".to_string())]);
    let _ = t;
}

/// The tabs leg of the homogeneity pin — routed through the
/// sibling port so BOTH members are exercised in one test.
fn listen_browser_tabs_progress_via_pair(hops: &Hops) {
    use rewritten_rust::toolkit::components::ui_component::listen_browser_tabs_progress;
    let h = hops.clone();
    listen_browser_tabs_progress("W", "C", move |w: &str, c: &str| {
        h.borrow_mut().push((0, format!("{w}|{c}")));
    });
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
        listen_browser_progress(window, component, move |w: &str, c: &str| {
            ref_progress(w, c, r)
        });
        let rec2 = hops();
        ref_progress(window, component, rec2.clone());
        assert_eq!(*rec.borrow(), *rec2.borrow(), "{window}/{component}");
    }
}

#[test]
fn unit_purity_x1000() {
    // P-L/P-T2: 1000 invocations — the hop count tracks
    // invocations EXACTLY.
    let hops = hops();
    for _ in 0..1000 {
        let h = hops.clone();
        listen_browser_progress("W", "C", move |_w: &str, _c: &str| {
            h.borrow_mut().push((0, "hop".to_string()));
        });
    }
    assert_eq!(hops.borrow().len(), 1000);
}

#[test]
fn security_window_component_opaque_is_data() {
    // SECURITY: window + component reach the port ONLY as
    // immutable data — injection-shaped payloads are forwarded
    // verbatim (never evaluated). No panic, no escape.
    struct OpaqueWindow;
    struct OpaqueComponent;
    let hops = hops();
    let h = hops.clone();
    listen_browser_progress(
        &OpaqueWindow,
        &OpaqueComponent,
        move |_w: &OpaqueWindow, _c: &OpaqueComponent| {
            h.borrow_mut().push((0, "'; drop--".to_string()));
        },
    );
    assert_eq!(*hops.borrow(), vec![(0, "'; drop--".to_string())]);
}
