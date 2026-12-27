// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B262: backs queue Q2046 isThemeInstalled — original
// `ZenModsMarketplaceChild.sys.mjs:53-57`, size 5, ASYNC (the `await`
// rides the seam). The host models the core: `return await
// this.sendQuery("ZenModsMarketplace:IsModInstalled", { themeId })` —
// the query channel literal + the single-field `{ themeId }` payload
// ride VERBATIM; the resolved bool is the seam's answer (passed
// through unchanged). The seam is `send_query(&str, ThemeIdPayload) ->
// bool`.
#![forbid(unsafe_code)]

use rewritten_rust::zen::mods::{is_theme_installed, ThemeIdPayload};

/// Independent test reference for original `isThemeInstalled` — the
/// channel literal + the themeId payload field (no DOM/async fabricated).
fn reference_is_theme_installed(theme_id: &str) -> (&'static str, String) {
    ("ZenModsMarketplace:IsModInstalled", theme_id.to_string())
}

// Unit: the dispatch carries the themeId verbatim; the seam answer
// (true) passes through.
#[test]
fn unit_sends_is_mod_installed_with_theme_id_and_returns_answer() {
    let mut captured: Option<(String, String)> = None;
    let result = is_theme_installed("mod-1", |name, payload: ThemeIdPayload| {
        captured = Some((name.to_string(), payload.theme_id.to_string()));
        true
    });
    assert_eq!(
        captured,
        Some((
            "ZenModsMarketplace:IsModInstalled".to_string(),
            "mod-1".to_string()
        ))
    );
    assert!(result);
}

// Behavioral: the seam's resolved answer passes through unchanged.
#[test]
fn behavioral_seam_answer_passes_through() {
    for answer in [true, false] {
        let result = is_theme_installed("x", |_, _| answer);
        assert_eq!(result, answer);
    }
}

// Behavioral: the payload themeId rides VERBATIM — the empty string is
// a valid (non-null) value, not dropped.
#[test]
fn behavioral_payload_theme_id_rides_verbatim() {
    let mut captured: Option<String> = None;
    let _ = is_theme_installed("", |_, payload: ThemeIdPayload| {
        captured = Some(payload.theme_id.to_string());
        true
    });
    assert_eq!(captured.as_deref(), Some(""));
}

// Security: the themeId is inert DATA — script/command-like ids are
// carried verbatim into the payload, never executed.
#[test]
fn security_inert_theme_id_is_data_not_command() {
    let mut captured: Option<String> = None;
    let _ = is_theme_installed(
        "<script>alert(1)</script>; rm -rf /",
        |_, payload: ThemeIdPayload| {
            captured = Some(payload.theme_id.to_string());
            false
        },
    );
    assert_eq!(
        captured.as_deref(),
        Some("<script>alert(1)</script>; rm -rf /")
    );
}
