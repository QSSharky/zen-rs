// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `updateMetadata()` —
// `src/zen/media/ZenMediaController.sys.mjs:216` (Q1911): the
// metadata text updater with the `|| ""` falsy fallback + the
// two-leg tail. Pins from probe b114_probe.js P1/P3 (Node v24
// host-language reimplementation with recording harness; NOT
// original-code runs).
use rewritten_rust::zen::media::update_metadata;
use std::cell::RefCell;

#[derive(Default)]
struct Harness {
    log: RefCell<Vec<String>>,
}

fn run(h: &Harness, title: Option<&str>, artist: Option<&str>) {
    let title = title.map(str::to_string);
    let artist = artist.map(str::to_string);
    update_metadata(
        || (title.clone(), artist.clone()),
        |t| h.log.borrow_mut().push(format!("title:{t}")),
        |a| h.log.borrow_mut().push(format!("artist:{a}")),
        || h.log.borrow_mut().push("updateIcon".to_string()),
        || h.log.borrow_mut().push("updateLabelOverflows".to_string()),
    );
}

#[test]
fn unit_full_metadata_order() {
    // P1a: getMetadata → title → artist → updateIcon →
    // updateLabelOverflows (the source order at :217-221).
    let h = Harness::default();
    run(&h, Some("Song"), Some("Band"));
    assert_eq!(
        *h.log.borrow(),
        vec![
            "title:Song".to_string(),
            "artist:Band".to_string(),
            "updateIcon".to_string(),
            "updateLabelOverflows".to_string()
        ]
    );
}

#[test]
fn unit_undefined_falls_back_empty() {
    // P1b: undefined fields (None) → "" (the `|| ""` fallback).
    let h = Harness::default();
    run(&h, None, None);
    assert_eq!(
        *h.log.borrow(),
        vec![
            "title:".to_string(),
            "artist:".to_string(),
            "updateIcon".to_string(),
            "updateLabelOverflows".to_string()
        ]
    );
}

#[test]
fn unit_empty_string_falsy() {
    // P1c: an EMPTY string is falsy in JS — the result is ""
    // identical to the fallback (Some("") → "" — the mapping is
    // result-equivalent).
    let h = Harness::default();
    run(&h, Some(""), Some(""));
    assert_eq!(h.log.borrow()[0], "title:");
    assert_eq!(h.log.borrow()[1], "artist:");
}

#[test]
fn unit_tail_order_icon_then_overflows() {
    // P1e: the tail legs fire in FIXED order — updateIcon FIRST,
    // updateLabelOverflows SECOND (the :220-221 order).
    let h = Harness::default();
    run(&h, Some("T"), Some("A"));
    let log = h.log.borrow();
    assert_eq!(log[2], "updateIcon");
    assert_eq!(log[3], "updateLabelOverflows");
}

#[test]
fn unit_tail_always_fires() {
    // The two tail legs fire UNCONDITIONALLY (no guard between the
    // text writes and the tail — every leg runs per call).
    let h = Harness::default();
    let mut icons = 0;
    let mut overflows = 0;
    update_metadata(
        || (None, None),
        |_| {},
        |_| {},
        || icons += 1,
        || overflows += 1,
    );
    assert_eq!(icons, 1);
    assert_eq!(overflows, 1);
}

#[test]
fn unit_unicode_metadata() {
    // The f64-domain analogue for text: Unicode titles pass
    // through RAW (no escaping — the textContent seam receives
    // the exact string).
    let h = Harness::default();
    run(&h, Some("Трек — Юникод"), Some("Исполнитель"));
    assert_eq!(h.log.borrow()[0], "title:Трек — Юникод");
    assert_eq!(h.log.borrow()[1], "artist:Исполнитель");
}

#[test]
fn family_icon_leg_is_q1912() {
    // P3a: the 4th leg IS updateIcon (Q1912) — the chain: metadata
    // change → text writes → icon → overflow recalc. The port
    // receives it as a seam; the caller wires the Q1912 port.
    let mut icon_ran = false;
    update_metadata(
        || (Some("X".to_string()), None),
        |_| {},
        |_| {},
        || icon_ran = true, // the wired Q1912 leg
        || {},
    );
    assert!(icon_ran);
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical logs.
    let h = Harness::default();
    for _ in 0..1000 {
        run(&h, Some("S"), Some("B"));
    }
    assert_eq!(h.log.borrow().len(), 4000);
    assert_eq!(h.log.borrow()[0], h.log.borrow()[4]);
}

#[test]
fn security_no_surface() {
    // The domain is the metadata strings + four seams: hostile
    // content is inert text (no format-string injection — the
    // strings are data, never patterns).
    let h = Harness::default();
    run(&h, Some("{}{:#?}"), Some("<script>"));
    assert_eq!(h.log.borrow()[0], "title:{}{:#?}");
    assert_eq!(h.log.borrow()[1], "artist:<script>");
}
