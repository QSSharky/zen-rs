// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::common::multi_window::current_operating_system;

// Pins from probe b413_probe.js O1-O8 (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenCommonUtils.mjs:12 — the queue row Q0727 (exact line, no
// ranges). The appinfo.OS read rides the host seam (the port owns
// the kZenOSToSmallName constant + the exact-key lookup).

#[test]
fn unit_winnt() {
    // JS :7/:14 — "WINNT" answers "windows" VERBATIM (O1).
    assert_eq!(current_operating_system("WINNT"), Some("windows"));
}

#[test]
fn unit_darwin() {
    // JS :8 — "Darwin" answers "macos" (O2).
    assert_eq!(current_operating_system("Darwin"), Some("macos"));
}

#[test]
fn unit_linux() {
    // JS :9 — "Linux" answers "linux" (O3).
    assert_eq!(current_operating_system("Linux"), Some("linux"));
}

#[test]
fn edge_unknown_key() {
    // JS :14 — an unknown key answers undefined → the Rust None (O4).
    assert_eq!(current_operating_system("SunOS"), None);
}

#[test]
fn edge_case_sensitive() {
    // JS :14 — the lookup is the exact object-key match: "winnt" /
    // "darwin" (lowercase) are NOT keys → undefined (O5).
    assert_eq!(current_operating_system("winnt"), None);
    assert_eq!(current_operating_system("darwin"), None);
    assert_eq!(current_operating_system("linux"), None);
}

#[test]
fn edge_empty_string() {
    // JS :14 — "" is not an own key → undefined (O6).
    assert_eq!(current_operating_system(""), None);
}

#[test]
fn edge_proto_chain_own_keys() {
    // QUIRK O7 (the B360 trigger_display prototype class — recorded
    // NOT fixed): the JS map is a PLAIN object literal — the lookup
    // reaches the Object.prototype chain ("toString"/"constructor"/
    // "__proto__" answer the prototype VALUES, not undefined); the
    // port's guard is OWN-KEYS membership → None for those.
    assert_eq!(current_operating_system("toString"), None);
    assert_eq!(current_operating_system("constructor"), None);
    assert_eq!(current_operating_system("__proto__"), None);
}

#[test]
fn unit_map_verbatim() {
    // JS :6-10 — the three entries VERBATIM (the keys exact-case,
    // the values exact); the three answers are pairwise distinct
    // (the identity leg — no transform, O8).
    let win = current_operating_system("WINNT");
    let mac = current_operating_system("Darwin");
    let lin = current_operating_system("Linux");
    assert_eq!(win, Some("windows"));
    assert_eq!(mac, Some("macos"));
    assert_eq!(lin, Some("linux"));
    assert_ne!(win, mac);
    assert_ne!(mac, lin);
    assert_ne!(win, lin);
}
