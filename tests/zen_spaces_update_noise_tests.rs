// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B371 (2026-12-20): backs queue Q2481 updateNoise — original
// ZenGradientGenerator.mjs:1882. Ground truth: probe b371_probe.js
// 26/26 (pins U1-U9, W1-W2). The setGrainLayer/strength siblings
// (Q2482/Q2483 — the delegation legs) are exercised THROUGH the
// internal delegation (witnessed by the seam fires); the W1/W2
// pins import their canonical names as the witnesses (the B369
// W2 precedent; the B348 self-citation discipline).
#![forbid(unsafe_code)]

use rewritten_rust::zen::spaces::strength;
use rewritten_rust::zen::spaces::update_noise;
use rewritten_rust::zen::spaces::NoiseState;
use std::cell::RefCell;
use std::collections::HashMap;

const BROWSER: u64 = 101;
const TOOLBAR: u64 = 202;

/// The parseFloat stand-in (the host seam parses simple decimals —
/// the real JS parser is FFI host-side).
fn parse_stand_in(s: &str) -> f64 {
    match s.parse::<f64>() {
        Ok(v) => v,
        Err(_) => f64::NAN,
    }
}

/// The shared harness: one run of the tree with the capture logs
/// (attrs / reads / getter order) + the written state.
fn run_update(
    texture: &str,
    texture_type: &str,
    state: NoiseState,
) -> (
    NoiseState,
    Vec<(u64, String, String)>,
    Vec<(u64, String, String)>,
    Vec<String>,
) {
    let store: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
    let attrs: RefCell<Vec<(u64, String, String)>> = RefCell::new(Vec::new());
    let reads: RefCell<Vec<(u64, String, String)>> = RefCell::new(Vec::new());
    let getter_log: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let out = update_noise(
        texture,
        texture_type,
        state,
        || {
            getter_log.borrow_mut().push("browser".to_string());
            BROWSER
        },
        || {
            getter_log.borrow_mut().push("toolbar".to_string());
            TOOLBAR
        },
        |e, n, v| attrs.borrow_mut().push((e, n.to_string(), v.to_string())),
        |e, n, v| {
            store.borrow_mut().insert(n.to_string(), v.to_string());
        },
        |e, n| {
            let value = store.borrow().get(n).cloned().unwrap_or_default();
            reads.borrow_mut().push((e, n.to_string(), value.clone()));
            value
        },
        parse_stand_in,
    );
    let attrs_out = attrs.borrow().clone();
    let reads_out = reads.borrow().clone();
    let getter_out = getter_log.borrow().clone();
    (out, attrs_out, reads_out, getter_out)
}

fn initial() -> NoiseState {
    NoiseState {
        last_noise_texture: None,
        last_noise_texture_type: None,
    }
}

#[test]
fn behavioral_dedup_silent() {
    // U1 — the dedup guard: the state MATCHES -> EARLY return,
    // NO seams fire (:1883-1887 — the getters/setters stay
    // silent; the state rides back unchanged).
    let state = NoiseState {
        last_noise_texture: Some("grain".to_string()),
        last_noise_texture_type: Some("grain".to_string()),
    };
    let (out, attrs, reads, getters) = run_update("grain", "grain", state.clone());
    assert!(attrs.is_empty());
    assert!(reads.is_empty());
    assert!(getters.is_empty());
    assert_eq!(out, state);
}

#[test]
fn behavioral_initial_fires() {
    // U2 — the initial state (null/null): the guard is false ->
    // the loop fires (both lazy legs + both grain layers — 4
    // attr calls: 2 per element).
    let (out, attrs, _reads, _getters) = run_update("grain", "noise", initial());
    assert_eq!(out.last_noise_texture, Some("grain".to_string()));
    assert_eq!(out.last_noise_texture_type, Some("noise".to_string()));
    assert_eq!(attrs.len(), 4);
}

#[test]
fn behavioral_written_state() {
    // U3 — the written state: {last_noise_texture,
    // last_noise_texture_type} (:1889-1891 — the field writes).
    let (out, _attrs, _reads, _getters) = run_update("grain", "grain", initial());
    assert_eq!(
        out,
        NoiseState {
            last_noise_texture: Some("grain".to_string()),
            last_noise_texture_type: Some("grain".to_string()),
        }
    );
}

#[test]
fn behavioral_lazy_order() {
    // U4 — the lazy ORDER: browser FIRST, then toolbar (:1893-
    // 1896 — the array literal order — the DONE Q2490/Q2491 legs).
    let (_out, _attrs, _reads, getters) = run_update("grain", "grain", initial());
    assert_eq!(getters, vec!["browser".to_string(), "toolbar".to_string()]);
}

#[test]
fn behavioral_both_elements() {
    // U5 — the grain legs: BOTH elements get the layers (browser
    // first — the element ids in the attr log; :1892-1896).
    let (_out, attrs, _reads, _getters) = run_update("grain", "grain", initial());
    let elements: Vec<u64> = attrs.iter().map(|a| a.0).collect();
    assert_eq!(elements, vec![BROWSER, BROWSER, TOOLBAR, TOOLBAR]);
}

#[test]
fn behavioral_internal_delegation_old_false() {
    // U6 — the internal delegation: old=false (:1902 default —
    // the attr names carry NO "-old" suffix through the tree).
    let (_out, attrs, _reads, _getters) = run_update("grain", "grain", initial());
    assert!(!attrs.iter().any(|a| a.1.contains("-old")));
}

#[test]
fn behavioral_partial_dedup() {
    // U7 — the partial dedup: the SAME texture but a DIFFERENT
    // type -> the guard's && (:1884-1885) is false -> proceeds.
    let state = NoiseState {
        last_noise_texture: Some("grain".to_string()),
        last_noise_texture_type: Some("grain".to_string()),
    };
    let (out, attrs, _reads, _getters) = run_update("grain", "noise", state);
    assert!(!attrs.is_empty());
    assert_eq!(out.last_noise_texture_type, Some("noise".to_string()));
}

#[test]
fn purity_deterministic() {
    // U8 — purity: identical inputs, identical outputs (x2 — the
    // written state + all logs).
    let run = || run_update("grain", "grain", initial());
    assert_eq!(run(), run());
}

#[test]
fn behavioral_sequence_dedup() {
    // U9 — the dedup SEQUENCE: first call writes, the SECOND
    // identical call dedups (the guard reads the UPDATED state —
    // the host applies the written state between calls).
    let (first, attrs1, _reads1, _getters1) = run_update("grain", "grain", initial());
    assert!(!attrs1.is_empty());
    let (_second, attrs2, _reads2, _getters2) = run_update("grain", "grain", first);
    assert!(attrs2.is_empty());
}

#[test]
fn purity_family() {
    // W1 — family purity: the whole family x2 identical (deep
    // equal — the update payload + the STANDALONE strength over
    // an empty store — the sibling canonical names are the
    // witnesses — the B369 W2 precedent).
    let run = || {
        let update = run_update("grain", "grain", initial());
        let standalone = strength("", BROWSER, |e, n| String::new(), parse_stand_in);
        (update, standalone)
    };
    assert_eq!(run(), run());
}

#[test]
fn behavioral_delegation_faithfulness() {
    // W2 — the delegation faithfulness: the base strength read in
    // the SET path equals the STANDALONE strength over the same
    // store value (:1911 nested link — the store holds the
    // just-written texture "0.4" -> 0.4 both ways).
    let (_out, _attrs, reads, _getters) = run_update("0.4", "grain", initial());
    let base_read = reads[0].2.clone();
    assert_eq!(base_read, "0.4");
    let in_path = parse_stand_in(&base_read);
    let standalone = strength("", BROWSER, |e, n| base_read.clone(), parse_stand_in);
    assert_eq!(in_path, standalone);
}
