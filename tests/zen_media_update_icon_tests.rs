// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `updateIcon()` —
// `src/zen/media/ZenMediaController.sys.mjs:224` (Q1912): the
// icon-URL picker + the list-style-image writer. Pins from probe
// b114_probe.js P2/P3 (Node v24 host-language reimplementation;
// NOT original-code runs).
use rewritten_rust::zen::media::{update_icon, update_metadata};
use std::cell::RefCell;

#[derive(Default)]
struct Harness {
    log: RefCell<Vec<String>>,
}

#[test]
fn unit_own_icon_wins() {
    // P2a: a truthy mIconURL → url(<own icon>) (the fallback never
    // builds).
    let h = Harness::default();
    update_icon(Some("https://example.com/icon.png"), "http://x", |v| {
        h.log.borrow_mut().push(v)
    });
    assert_eq!(
        *h.log.borrow(),
        vec!["url(https://example.com/icon.png)".to_string()]
    );
}

#[test]
fn unit_missing_icon_falls_back() {
    // P2b: no mIconURL (None) → the page-icon fallback with the
    // VERBATIM "page-icon:" prefix + the spec.
    let h = Harness::default();
    update_icon(None, "http://example.com", |v| h.log.borrow_mut().push(v));
    assert_eq!(
        *h.log.borrow(),
        vec!["url(page-icon:http://example.com)".to_string()]
    );
}

#[test]
fn unit_empty_icon_is_falsy() {
    // P2c: the EMPTY string is falsy in JS → the fallback (the
    // `||` semantics mirrored by the is_empty guard).
    let h = Harness::default();
    update_icon(Some(""), "http://y", |v| h.log.borrow_mut().push(v));
    assert_eq!(*h.log.borrow(), vec!["url(page-icon:http://y)".to_string()]);
}

#[test]
fn unit_spec_embedded_verbatim() {
    // P2d: the spec lands INSIDE the page-icon: prefix, untouched
    // (the template literal interpolation — no escaping).
    let h = Harness::default();
    update_icon(None, "chrome://browser/content.x", |v| {
        h.log.borrow_mut().push(v)
    });
    assert!(h.log.borrow()[0].contains("chrome://browser/content.x"));
    assert!(h.log.borrow()[0].starts_with("url(page-icon:"));
}

#[test]
fn unit_wrapper_verbatim() {
    // The final value wraps the URL in `url(...)` (the :227
    // template literal — both ends VERBATIM).
    let h = Harness::default();
    update_icon(Some("ICON"), "SPEC", |v| h.log.borrow_mut().push(v));
    let value = h.log.borrow()[0].clone();
    assert!(value.starts_with("url("));
    assert!(value.ends_with(')'));
    assert_eq!(value, "url(ICON)".to_string());
}

#[test]
fn unit_seam_fires_exactly_once() {
    // Exactly one style write per call (the single-statement body).
    let mut writes = 0;
    update_icon(None, "S", |_| writes += 1);
    assert_eq!(writes, 1);
}

#[test]
fn family_metadata_chain() {
    // P3a: updateMetadata's 4th leg IS this updater — the end-to-end
    // witness: the metadata port calls the icon leg; the icon port
    // builds the url(...) value (the caller wires them; both pins
    // hold independently).
    let h = Harness::default();
    update_metadata(
        || (Some("T".to_string()), Some("A".to_string())),
        |t| h.log.borrow_mut().push(format!("title:{t}")),
        |a| h.log.borrow_mut().push(format!("artist:{a}")),
        || update_icon(Some("ICON"), "SPEC", |v| h.log.borrow_mut().push(v)),
        || {},
    );
    let log = h.log.borrow();
    assert_eq!(log[0], "title:T");
    assert_eq!(log[2], "url(ICON)"); // the wired icon leg's output
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical values.
    let h = Harness::default();
    for _ in 0..1000 {
        update_icon(None, "http://s", |v| h.log.borrow_mut().push(v));
    }
    assert_eq!(h.log.borrow().len(), 1000);
    assert!(h
        .log
        .borrow()
        .iter()
        .all(|v| v == "url(page-icon:http://s)"));
}

#[test]
fn security_no_surface() {
    // The spec is DATA interpolated into the template — a hostile
    // spec cannot escape the url(...) wrapper (no format-string
    // injection: the interpolation is a single value slot).
    let h = Harness::default();
    update_icon(None, "{:#?}<script>", |v| h.log.borrow_mut().push(v));
    let value = h.log.borrow()[0].clone();
    assert!(value.contains("{:#?}<script>")); // verbatim data
    assert!(value.starts_with("url(page-icon:"));
}
