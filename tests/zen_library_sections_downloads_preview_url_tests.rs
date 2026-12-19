// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room units under test: `#previewUrl(download)` —
// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:295-301`
// (Q1555): the preview-URL resolver. THE SHARED PORT: the JS body
// is VERBATIM-IDENTICAL to the widget Q1497 `#previewUrl`
// (src/zen/library/ZenLibraryWidget.sys.mjs:580) — the port rides
// at widget.rs:359 (the clamp-family precedent: Q1770/Q1812/
// Q1968 share the selector_ops.rs:62 citation). This bin cites
// the DOWNLOADS line (the Q1555 attribution edge — the audit R4:
// the test cites this file:line and imports the name) and pins
// the behaviour through the existing port. Pins from probe
// b321_probe.js PV1-PV6 (36/36 — Node v24 host-language
// reimplementation).
use rewritten_rust::zen::library::widget::preview_url;
use std::cell::RefCell;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_not_succeeded_null_before_can_draw() {
    // PV1: the NOT-succeeded case — NULL, and the canDraw leg is
    // NEVER consulted (the && short-circuit).
    let can_draw_calls = RefCell::new(0usize);
    let r = preview_url(
        false,
        "/tmp/x.pdf",
        |_: &str| {
            *can_draw_calls.borrow_mut() += 1;
            true
        },
        |_| "uri".to_string(),
    );
    assert!(r.is_none());
    assert_eq!(*can_draw_calls.borrow(), 0);
}

#[test]
fn unit_empty_path_null() {
    // PV2: the succeeded + EMPTY path (the JS falsy) — NULL; the
    // canDraw leg skipped.
    let can_draw_calls = RefCell::new(0usize);
    let r = preview_url(
        true,
        "",
        |_: &str| {
            *can_draw_calls.borrow_mut() += 1;
            true
        },
        |_| "uri".to_string(),
    );
    assert!(r.is_none());
    assert_eq!(*can_draw_calls.borrow(), 0);
}

#[test]
fn unit_can_draw_false_null() {
    // PV3: the canDraw leg false — NULL.
    let r = preview_url(true, "/tmp/x.pdf", |_| false, |_| "uri".to_string());
    assert!(r.is_none());
}

#[test]
fn unit_all_true_uri_verbatim() {
    // PV4: everything true — the toFileURI answer rides through
    // and the path arrives VERBATIM.
    let seen = RefCell::new(Vec::<String>::new());
    let r = preview_url(
        true,
        "/tmp/x.pdf",
        |_: &str| true,
        |p: &str| {
            seen.borrow_mut().push(p.to_string());
            "file:///tmp/x.pdf".to_string()
        },
    );
    assert_eq!(r.as_deref(), Some("file:///tmp/x.pdf"));
    assert_eq!(seen.borrow().as_slice(), ["/tmp/x.pdf"]);
}

#[test]
fn unit_path_verbatim_into_can_draw() {
    // PV5: the path rides VERBATIM into the canDraw leg.
    let seen = RefCell::new(Vec::<String>::new());
    let r = preview_url(
        true,
        "/a/b.bin",
        |p: &str| {
            seen.borrow_mut().push(p.to_string());
            false
        },
        |_| "uri".to_string(),
    );
    assert!(r.is_none());
    assert_eq!(seen.borrow().as_slice(), ["/a/b.bin"]);
}

#[test]
fn unit_both_falsy_null() {
    // PV6: the NOT-succeeded + EMPTY path — NULL (the && yields
    // false; the guard fires once).
    let r = preview_url(false, "", |_| true, |_| "uri".to_string());
    assert!(r.is_none());
}

#[test]
fn unit_purity_x1000() {
    // PV6 complement: the resolver is PURE — 1000 identical runs
    // of both outcomes.
    for _ in 0..1000 {
        assert!(preview_url(false, "/p", |_| true, |_| "u".to_string()).is_none());
        assert_eq!(
            preview_url(true, "/p", |_| true, |_| "u".to_string()).as_deref(),
            Some("u")
        );
    }
}
