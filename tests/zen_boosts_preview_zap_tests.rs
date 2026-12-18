// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `previewZap(selector)` —
// `src/zen/boosts/ZenZapOverlayChild.sys.mjs:190` (Q0656 — size 17, SYNC):
// the FIXED three-leg order (tempShow → rAF body → cancelZap tail). Pins
// from probe b270_probe.js P1–P7 (Node v24 host-language reimplementation;
// NOT original-code runs). The rAF body captures the 'static seams (the
// B267/B268 Box precedent) → the log is an Rc<RefCell> with pre-clones.
use rewritten_rust::zen::boosts::preview_zap;
use std::cell::RefCell;
use std::rc::Rc;

fn run_preview_sync(
    selector: &str,
    initialized: bool,
    selection: Vec<u64>,
    log: &Rc<RefCell<Vec<String>>>,
) {
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    let l3 = Rc::clone(log);
    let l4 = Rc::clone(log);
    let l5 = Rc::clone(log);
    preview_zap(
        selector.to_string(),
        initialized,
        move |s| l1.borrow_mut().push(format!("tempShow({s})")),
        move |body| {
            l2.borrow_mut().push("raf:schedule".to_string());
            body();
        },
        move |s: &str| {
            l3.borrow_mut().push(format!("qsa({s})"));
            selection
        },
        move |sel: Vec<u64>| l4.borrow_mut().push(format!("showHighlight({sel:?})")),
        move || l5.borrow_mut().push("cancelZap".to_string()),
    );
}

#[test]
fn unit_fixed_order() {
    // P1: the FIXED order — tempShow, rAF schedule (+ the synchronous body
    // in this harness), cancelZap.
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    run_preview_sync("div.a", true, vec![1, 2], &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "tempShow(div.a)",
            "raf:schedule",
            "qsa(div.a)",
            "showHighlight([1, 2])",
            "cancelZap",
        ],
        "the fixed three-leg order"
    );
}

#[test]
fn unit_not_initialized_silent_body() {
    // P2: the rAF body !initialized → SILENT return (no qsa, no highlight);
    // tempShow + cancelZap are OUTSIDE the rAF — they already ran.
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    run_preview_sync("div.a", false, vec![1], &log);
    assert_eq!(
        *log.borrow(),
        vec!["tempShow(div.a)", "raf:schedule", "cancelZap"],
        "the silent body between the outer legs"
    );
}

#[test]
fn unit_empty_selection_no_highlight() {
    // P3: the empty selection → the query runs, the highlight is GATED.
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    run_preview_sync("div.a", true, vec![], &log);
    assert_eq!(
        *log.borrow(),
        vec!["tempShow(div.a)", "raf:schedule", "qsa(div.a)", "cancelZap"],
        "the length gate skips the highlight"
    );
}

#[test]
fn unit_selection_identity_flow() {
    // P4: the selection vec flows VERBATIM into showHighlight.
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    run_preview_sync("x", true, vec![5, 6, 7], &log);
    assert!(
        log.borrow()
            .contains(&"showHighlight([5, 6, 7])".to_string()),
        "the selection identity"
    );
}

#[test]
fn unit_selector_passthrough() {
    // P5: tempShow AND the rAF qsa see the SAME selector string.
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    run_preview_sync("sel-42", true, vec![], &log);
    let entries = log.borrow();
    assert_eq!(entries[0], "tempShow(sel-42)", "the reveal leg");
    assert!(
        entries.contains(&"qsa(sel-42)".to_string()),
        "the deferred query sees the same selector"
    );
}

#[test]
fn edge_deferred_raf_execution() {
    // The DEFERRED-frame order: the rAF seam CAPTURES the body (the host
    // runs it later) — the synchronous tail (cancelZap) PRECEDES the body
    // legs (the JS frame semantics; the probe harness ran it synchronously).
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let holder: Rc<RefCell<Option<Box<dyn FnOnce() + 'static>>>> = Rc::new(RefCell::new(None));
    let l1 = Rc::clone(&log);
    let l2 = Rc::clone(&log);
    let l3 = Rc::clone(&log);
    let h = Rc::clone(&holder);
    let l4 = Rc::clone(&log);
    let l5 = Rc::clone(&log);
    preview_zap(
        "div.a".to_string(),
        true,
        move |s| l1.borrow_mut().push(format!("tempShow({s})")),
        move |body| {
            l2.borrow_mut().push("raf:schedule".to_string());
            *h.borrow_mut() = Some(body);
        },
        move |s: &str| {
            l3.borrow_mut().push(format!("qsa({s})"));
            vec![9]
        },
        move |sel: Vec<u64>| l4.borrow_mut().push(format!("showHighlight({sel:?})")),
        move || l5.borrow_mut().push("cancelZap".to_string()),
    );
    assert_eq!(
        *log.borrow(),
        vec!["tempShow(div.a)", "raf:schedule", "cancelZap"],
        "the synchronous legs precede the frame"
    );
    if let Some(body) = holder.borrow_mut().take() {
        body();
    }
    assert_eq!(
        *log.borrow(),
        vec![
            "tempShow(div.a)",
            "raf:schedule",
            "cancelZap",
            "qsa(div.a)",
            "showHighlight([9])",
        ],
        "the body legs run AFTER the synchronous tail"
    );
}

#[test]
fn edge_eager_initialized() {
    // P6 (DIVERGENCE NOTE): the guard value is the EAGER parameter (the
    // B268 precedent — JS reads it inside the frame). initialized=true →
    // the body runs the query (the guard passed on the parameter).
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    run_preview_sync("div.a", true, vec![], &log);
    assert!(
        log.borrow().contains(&"qsa(div.a)".to_string()),
        "the eager guard value ran the body"
    );
}

#[test]
fn purity_1000_calls() {
    // P7: 1000 synchronous-frame calls — FIVE legs each (tempShow,
    // schedule, qsa, showHighlight, cancelZap).
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    for _ in 0..1000 {
        run_preview_sync("s", true, vec![1], &log);
    }
    assert_eq!(log.borrow().len(), 5000, "5 legs × 1000 calls");
}
