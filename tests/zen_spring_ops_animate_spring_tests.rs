// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B369 (2026-12-20): backs queue Q0789 animateSpring — original
// ZenUIManager.mjs:201. Ground truth: probe b369_probe.js 17/17
// (pins A1-A8, W1-W2). The map sibling (Q0790) is name-only in
// the doc comments (the B348 self-citation discipline); the W2
// pin imports its canonical name as the delegation witness. The
// map import is the MODULE PATH (the B161 collision precedent —
// map is NOT common-level re-exported).
#![forbid(unsafe_code)]

use rewritten_rust::zen::common::spring_ops::map;
use rewritten_rust::zen::common::spring_ops::{
    animate_spring, AnimatedElement, SpringAnimateParams,
};
use rewritten_rust::zen::common::spring_progress;
use std::collections::HashMap;

type Sampled = HashMap<String, Vec<f64>>;
type Payload = (Sampled, SpringAnimateParams);

fn sample_spring(duration: f64, bounce: f64) -> (Vec<f64>, f64) {
    let full = spring_progress(duration, bounce);
    (full.progress, full.duration)
}

#[test]
fn behavioral_spring_delegation() {
    // A1 — the spring delegation witnessed: the opacity series
    // is the clamped lerp over the REAL spring_progress series
    // (:207-217 — the internal delegation chain).
    let (progress, _settle) = sample_spring(100.0, 0.0);
    let expected: Vec<f64> = progress.iter().map(|p| map(*p, 0.0, 1.0, true)).collect();
    let seen = std::cell::RefCell::new(None::<Payload>);
    animate_spring(
        AnimatedElement,
        &[("opacity".to_string(), (0.0, 1.0))],
        100.0,
        0.0,
        30.0,
        "none",
        |_el, sampled, params| *seen.borrow_mut() = Some((sampled, params)),
    );
    let payload = seen.borrow().clone();
    let (sampled, _params) = payload.expect("seam fired");
    assert_eq!(sampled.get("opacity"), Some(&expected));
}

#[test]
fn behavioral_x_no_clamp() {
    // A2 — the NO-clamp property: "x" series = the unclamped lerp
    // over the progress (the clamp check is per-property — :213).
    let (progress, _settle) = sample_spring(100.0, 0.0);
    let expected: Vec<f64> = progress.iter().map(|p| map(*p, 0.0, 2.0, false)).collect();
    let seen = std::cell::RefCell::new(None::<Payload>);
    animate_spring(
        AnimatedElement,
        &[("x".to_string(), (0.0, 2.0))],
        100.0,
        0.0,
        30.0,
        "none",
        |_el, sampled, params| *seen.borrow_mut() = Some((sampled, params)),
    );
    let payload = seen.borrow().clone();
    let (sampled, _params) = payload.expect("seam fired");
    assert_eq!(sampled.get("x"), Some(&expected));
}

#[test]
fn behavioral_multi_property() {
    // A3 — multi-property: opacity CLAMPED + x UNCLAMPED in the
    // SAME call (the per-property clamp — :213).
    let (progress, _settle) = sample_spring(100.0, 0.0);
    let opacity: Vec<f64> = progress.iter().map(|p| map(*p, 0.0, 1.0, true)).collect();
    let x: Vec<f64> = progress.iter().map(|p| map(*p, 0.0, 2.0, false)).collect();
    let seen = std::cell::RefCell::new(None::<Payload>);
    animate_spring(
        AnimatedElement,
        &[
            ("opacity".to_string(), (0.0, 1.0)),
            ("x".to_string(), (0.0, 2.0)),
        ],
        100.0,
        0.0,
        30.0,
        "none",
        |_el, sampled, params| *seen.borrow_mut() = Some((sampled, params)),
    );
    let payload = seen.borrow().clone();
    let (sampled, _params) = payload.expect("seam fired");
    assert_eq!(sampled.get("opacity"), Some(&opacity));
    assert_eq!(sampled.get("x"), Some(&x));
}

#[test]
fn edge_empty_keyframes() {
    // A4 — the empty keyframes: the seam STILL fires with the
    // EMPTY sampled (the loop skips — :212).
    let seen = std::cell::RefCell::new(None::<Payload>);
    animate_spring(
        AnimatedElement,
        &[],
        100.0,
        0.0,
        30.0,
        "none",
        |_el, sampled, params| *seen.borrow_mut() = Some((sampled, params)),
    );
    let payload = seen.borrow().clone();
    let (sampled, _params) = payload.expect("seam fired");
    assert!(sampled.is_empty());
}

#[test]
fn behavioral_verbatim_params() {
    // A5 — the VERBATIM params: easing "linear" (:221), duration
    // = settleDuration (the REAL spring_progress duration —
    // :207-210), delay/fill passthrough (:218-222).
    let (_progress, settle) = sample_spring(100.0, 0.0);
    let seen = std::cell::RefCell::new(None::<Payload>);
    animate_spring(
        AnimatedElement,
        &[],
        100.0,
        0.0,
        30.0,
        "none",
        |_el, _sampled, params| *seen.borrow_mut() = Some((HashMap::new(), params)),
    );
    let payload = seen.borrow().clone();
    let (_sampled, params) = payload.expect("seam fired");
    assert_eq!(params.easing, "linear");
    assert_eq!(params.duration, settle);
    assert_eq!(params.delay, 30.0);
    assert_eq!(params.fill, "none");
}

#[test]
fn behavioral_resolved_passthrough() {
    // A6 — the resolved-values passthrough: the port does NOT
    // re-apply the JS defaults (bounce = 0, delay = 0, fill =
    // "none" — host-resolved): non-default values ride through
    // and the settle duration follows the NON-default bounce
    // (:207-210 — the delegation uses the resolved bounce).
    let (_progress, settle) = sample_spring(100.0, 0.5);
    let seen = std::cell::RefCell::new(None::<Payload>);
    animate_spring(
        AnimatedElement,
        &[],
        100.0,
        0.5,
        25.0,
        "forwards",
        |_el, _sampled, params| *seen.borrow_mut() = Some((HashMap::new(), params)),
    );
    let payload = seen.borrow().clone();
    let (_sampled, params) = payload.expect("seam fired");
    assert_eq!(params.delay, 25.0);
    assert_eq!(params.fill, "forwards");
    assert_eq!(params.duration, settle);
}

#[test]
fn purity_deterministic() {
    // A7 — purity: identical inputs, identical seam payloads
    // (x2).
    let run = || {
        let seen = std::cell::RefCell::new(None::<Payload>);
        animate_spring(
            AnimatedElement,
            &[("opacity".to_string(), (0.0, 1.0))],
            100.0,
            0.0,
            30.0,
            "none",
            |_el, sampled, params| *seen.borrow_mut() = Some((sampled, params)),
        );
        let payload = seen.borrow().clone();
        payload
    };
    assert_eq!(run(), run());
}

#[test]
fn behavioral_element_passthrough() {
    // A8 — the element passthrough: the seam fires (received the
    // handle — AnimatedElement is an opaque unit marker; the
    // indistinguishability limitation is recorded in the port
    // doc; the forward is witnessed by the call — :218).
    let calls = std::cell::Cell::new(0u32);
    animate_spring(
        AnimatedElement,
        &[],
        100.0,
        0.0,
        0.0,
        "none",
        |_el, _sampled, _params| calls.set(calls.get() + 1),
    );
    assert_eq!(calls.get(), 1);
}

#[test]
fn purity_family() {
    // W1 — family purity: the whole family x2 identical (deep
    // equal — the animate_spring payload + the standalone map).
    let run = || {
        let seen = std::cell::RefCell::new(None::<Payload>);
        animate_spring(
            AnimatedElement,
            &[("opacity".to_string(), (0.0, 1.0))],
            100.0,
            0.0,
            30.0,
            "none",
            |_el, sampled, params| *seen.borrow_mut() = Some((sampled, params)),
        );
        let payload = seen.borrow().clone();
        (payload, map(0.75, 0.0, 2.0, true))
    };
    assert_eq!(run(), run());
}

#[test]
fn behavioral_delegation_faithfulness() {
    // W2 — the delegation faithfulness: the opacity series equals
    // the STANDALONE map over the same progress series (the
    // :214-217 nested link is faithful element-wise).
    let (progress, _settle) = sample_spring(100.0, 0.0);
    let series: Vec<f64> = progress.iter().map(|p| map(*p, 0.0, 1.0, true)).collect();
    let seen = std::cell::RefCell::new(None::<Payload>);
    animate_spring(
        AnimatedElement,
        &[("opacity".to_string(), (0.0, 1.0))],
        100.0,
        0.0,
        30.0,
        "none",
        |_el, sampled, params| *seen.borrow_mut() = Some((sampled, params)),
    );
    let payload = seen.borrow().clone();
    let (sampled, _params) = payload.expect("seam fired");
    assert_eq!(sampled.get("opacity"), Some(&series));
}
