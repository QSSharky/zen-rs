// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room units under test: `#iconUrl(download)` —
// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:281-288`
// (Q1554): the row icon-URL builder (the downloads row-helper
// family). Pins from probe b321_probe.js (36/36 — Node v24
// host-language reimplementation).
use rewritten_rust::zen::library::sections::downloads_lifecycle::icon_url;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_empty_path_unknown_icon() {
    // IC1: the empty path (the JS falsy) — the VERBATIM
    // unknown-icon literal.
    assert_eq!(icon_url("", true), "moz-icon://.unknown?size=32");
}

#[test]
fn unit_null_path_maps_to_empty_unknown() {
    // IC2: the JS null/undefined path — the host maps it onto the
    // EMPTY &str (the widget Q1497 precedent: both falsy) — the
    // unknown icon; the succeeded flag does NOT influence it.
    assert_eq!(icon_url("", true), "moz-icon://.unknown?size=32");
    assert_eq!(icon_url("", false), "moz-icon://.unknown?size=32");
}

#[test]
fn unit_succeeded_suffix() {
    // IC3: the present path + succeeded — the "&state=normal"
    // suffix.
    assert_eq!(
        icon_url("/tmp/x.pdf", true),
        "moz-icon:///tmp/x.pdf?size=32&state=normal"
    );
}

#[test]
fn unit_not_succeeded_no_suffix() {
    // IC4: the present path + NOT succeeded — NO suffix.
    assert_eq!(
        icon_url("/tmp/x.pdf", false),
        "moz-icon:///tmp/x.pdf?size=32"
    );
}

#[test]
fn unit_path_verbatim_in_template() {
    // IC5: the path rides VERBATIM into the template (special
    // characters included).
    assert_eq!(
        icon_url("a b&c=d", true),
        "moz-icon://a b&c=d?size=32&state=normal"
    );
}

#[test]
fn unit_slash_is_truthy() {
    // IC6: "/" is a PRESENT path (truthy) — NOT the unknown icon.
    assert_eq!(icon_url("/", false), "moz-icon:///?size=32");
}

#[test]
fn unit_purity_x1000() {
    // IC7: the builder is PURE — 1000 identical runs.
    for _ in 0..1000 {
        assert_eq!(icon_url("", true), "moz-icon://.unknown?size=32");
        assert_eq!(icon_url("/p", true), "moz-icon:///p?size=32&state=normal");
    }
}
