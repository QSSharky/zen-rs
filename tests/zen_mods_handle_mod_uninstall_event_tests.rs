// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B262: backs queue Q2050 handleModUninstallEvent — original
// `ZenModsMarketplaceChild.sys.mjs:135-142`, size 8, ASYNC (vestigial —
// no `await` inside). The host models the core: `const button =
// event.target; button.disabled = true` (a DOM write — RECORDED, NOT
// fabricated); `const modId = button.getAttribute("zen-theme-id")`
// (the attribute read — null when absent); `sendAsyncMessage(
// "ZenModsMarketplace:UninstallMod", { modId })`. The attribute name +
// channel literal ride VERBATIM; the modId is null (None) when the
// zen-theme-id attribute is absent, "" when present-but-empty. The seam
// is `send_async_message(&str, UninstallModPayload)`.
#![forbid(unsafe_code)]

use rewritten_rust::zen::mods::{handle_mod_uninstall_event, ThemeButton};

/// Independent test reference for original `handleModUninstallEvent` —
/// the channel literal + the modId (the zen-theme-id attribute value or
/// null). No DOM/events fabricated.
fn reference_uninstall(attr: Option<&str>) -> (String, Option<String>) {
    (
        "ZenModsMarketplace:UninstallMod".to_string(),
        attr.map(|s| s.to_string()),
    )
}

// Unit: a present zen-theme-id attribute is read into the modId.
#[test]
fn unit_reads_zen_theme_id_and_sends_uninstall() {
    let button = ThemeButton::new(Some("mod-7".to_string()));
    let mut captured: Option<(String, Option<String>)> = None;
    handle_mod_uninstall_event(&button, |name, payload| {
        captured = Some((name.to_string(), payload.mod_id.map(|s| s.to_string())));
    });
    assert_eq!(
        captured,
        Some((
            "ZenModsMarketplace:UninstallMod".to_string(),
            Some("mod-7".to_string())
        ))
    );
}

// Branch: the zen-theme-id attribute is ABSENT — getAttribute returns
// null, so the modId rides null (None).
#[test]
fn unit_absent_attribute_yields_null_mod_id() {
    let button = ThemeButton::new(None);
    let mut captured: Option<Option<String>> = None;
    handle_mod_uninstall_event(&button, |_, payload| {
        captured = Some(payload.mod_id.map(|s| s.to_string()));
    });
    assert_eq!(captured, Some(None));
}

// Edge: a present-but-EMPTY attribute is a valid value — "" rides
// VERBATIM (not confused with the absent null).
#[test]
fn unit_empty_attribute_rides_empty_verbatim() {
    let button = ThemeButton::new(Some("".to_string()));
    let mut captured: Option<Option<String>> = None;
    handle_mod_uninstall_event(&button, |_, payload| {
        captured = Some(payload.mod_id.map(|s| s.to_string()));
    });
    assert_eq!(captured, Some(Some("".to_string())));
}

// Behavioral: present / empty / absent all match the reference.
#[test]
fn behavioral_equivalence_matches_independent_reference() {
    for attr in [Some("mod-7"), Some(""), None] {
        let button = ThemeButton::new(attr.map(|s| s.to_string()));
        let mut captured: Option<(String, Option<String>)> = None;
        handle_mod_uninstall_event(&button, |name, payload| {
            captured = Some((name.to_string(), payload.mod_id.map(|s| s.to_string())));
        });
        assert_eq!(captured, Some(reference_uninstall(attr)));
    }
}

// Security: the attribute value is inert DATA — script/command-like ids
// are carried verbatim into the payload, never executed.
#[test]
fn security_inert_attribute_is_data_not_command() {
    let button = ThemeButton::new(Some("; rm -rf /".to_string()));
    let mut captured: Option<Option<String>> = None;
    handle_mod_uninstall_event(&button, |_, payload| {
        captured = Some(payload.mod_id.map(|s| s.to_string()));
    });
    assert_eq!(captured, Some(Some("; rm -rf /".to_string())));
}
