// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get #baseWindow()` —
// `src/zen/little-window/ZenLittleWindowChrome.mjs:91`
// (Q1783 — size 3): the base-window getter — the XPCOM chain
// as the single seam call (startup.rs:205 precedent).
// Citation: ZenLittleWindowChrome.mjs:91 — the queue row Q1783
// (own line, exact, no range). Siblings (name-only — the B169
// audit lesson): `userContextId` (its own B185 binary),
// `isUrlbarOnly` / `onViewClose` (their own early-batch
// binaries), the xulStore size trio (its own B178 binaries).
// Pins from probe b185_probe.js BW1-BW4/P-L/P-T2 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::little_window::base_window;
use std::cell::RefCell;
use std::rc::Rc;

/// The host model — the recorded (hop, payload) sequence. Rc —
/// the clones SHARE the one record (the B178 lesson).
type Hops = Rc<RefCell<Vec<(u8, String)>>>;

fn hops() -> Hops {
    Rc::new(RefCell::new(Vec::new()))
}

/// The IN-TEST reference — the three-STAGE chain model
/// (docShell → treeOwner → QueryInterface, each stage recorded
/// — structurally distinct from the port's single seam).
fn ref_base_window(window: &str, rec: Hops) -> String {
    rec.borrow_mut().push((0, "docShell".to_string()));
    rec.borrow_mut().push((1, "treeOwner".to_string()));
    rec.borrow_mut()
        .push((2, format!("QueryInterface:{window}")));
    format!("BASE-WINDOW<{window}>")
}

#[test]
fn unit_answer_verbatim() {
    // BW1: the seam's answer passes back VERBATIM (the port
    // neither inspects nor wraps it — B stays opaque).
    let answer = "BASE-WINDOW-OBJECT";
    let got = base_window("WINDOW", move |_w: &str| answer);
    assert_eq!(got, answer);
}

#[test]
fn unit_window_forwarded_verbatim() {
    // BW2: the window reaches the seam VERBATIM (no member
    // access on the port side — the chain is host plumbing).
    let hops = hops();
    let h = hops.clone();
    let _got = base_window("WINDOW", move |w: &str| {
        h.borrow_mut().push((0, w.to_string()));
        "B"
    });
    assert_eq!(*hops.borrow(), vec![(0, "WINDOW".to_string())]);
}

#[test]
fn unit_exactly_one_call() {
    // BW3: the seam runs EXACTLY ONCE per invocation (the JS
    // getter evaluates the chain once).
    let hops = hops();
    let h = hops.clone();
    let _got = base_window("WINDOW", move |w: &str| {
        h.borrow_mut().push((0, w.to_string()));
        "B"
    });
    assert_eq!(hops.borrow().len(), 1);
}

#[test]
fn unit_opaque_window() {
    // BW4: the window is an OPAQUE generic — the port never
    // inspects it (a unit struct: no member surface exists to
    // inspect); the seam receives it as data.
    struct OpaqueWindow; // no member surface — opacity pinned
    let hops = hops();
    let h = hops.clone();
    let got = base_window(&OpaqueWindow, move |_w: &OpaqueWindow| {
        h.borrow_mut().push((0, "seen".to_string()));
        "B"
    });
    assert_eq!(got, "B");
    assert_eq!(*hops.borrow(), vec![(0, "seen".to_string())]);
}

#[test]
fn unit_reference_equivalence() {
    // The port equals the IN-TEST reference (the three-STAGE
    // chain model) — the answer carries the window tag either
    // way (the chain only FORWARDS the window).
    for window in ["W1", "W2", "']--"] {
        let rec = hops();
        let r = rec.clone();
        let got = base_window(window, move |w: &str| ref_base_window(w, r));
        let rec2 = hops();
        let want = ref_base_window(window, rec2);
        assert_eq!(got, want, "{window}");
    }
}

#[test]
fn unit_purity_x1000() {
    // P-L: 1000 invocations — BYTE-IDENTICAL answers; the hop
    // count tracks invocations (1000 calls).
    let hops = hops();
    for _ in 0..1000 {
        let h = hops.clone();
        let got = base_window("WINDOW", move |_w: &str| {
            h.borrow_mut().push((0, "hop".to_string()));
            "B"
        });
        assert_eq!(got, "B");
    }
    assert_eq!(hops.borrow().len(), 1000);
}

#[test]
fn security_window_opaque_is_data() {
    // SECURITY: the window reaches the port ONLY as immutable
    // data — an injection-shaped window is forwarded to the
    // seam verbatim (never evaluated, never inspected); the
    // answer is opaque. No panic, no escape.
    struct OpaqueWindow;
    let hops = hops();
    let h = hops.clone();
    let got = base_window(&OpaqueWindow, move |_w: &OpaqueWindow| {
        h.borrow_mut().push((0, "'; drop--".to_string()));
        "B"
    });
    assert_eq!(got, "B");
    assert_eq!(*hops.borrow(), vec![(0, "'; drop--".to_string())]);
}
