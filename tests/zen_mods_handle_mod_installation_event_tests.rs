// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B262: backs queue Q2051 handleModInstallationEvent — original
// `ZenModsMarketplaceChild.sys.mjs:144-159`, size 16, ASYNC (vestigial —
// no `await` inside). The host models the core branch: `if (event.target)
// { button.disabled = true` (DOM write — RECORDED, NOT fabricated);
// `modId = button.getAttribute("zen-theme-id") } else { modId =
// event.themeId ?? event.modId ?? event.id }` — the nullish-coalescing
// fallback chain ("" is NOT nullish, so an empty themeId WINS; null /
// undefined fall through). Then `sendAsyncMessage(
// "ZenModsMarketplace:InstallMod", { modId })`. The channel literal +
// attribute name ride VERBATIM; the modId is null (None) when neither
// leg yields a value. The seam is
// `send_async_message(&str, InstallModPayload)`.
#![forbid(unsafe_code)]

use rewritten_rust::zen::mods::{handle_mod_installation_event, InstallEventSource, ThemeButton};

/// Capture helper: runs the port over one event source and returns the
/// dispatched (channel, modId) pair. modId is None for null/absent.
fn capture(source: InstallEventSource) -> (String, Option<String>) {
    let mut captured: Option<(String, Option<String>)> = None;
    handle_mod_installation_event(source, |name, payload| {
        captured = Some((name.to_string(), payload.mod_id.map(|s| s.to_string())));
    });
    captured.expect("the dispatch always fires")
}

// Unit: the target-button path reads the zen-theme-id attribute.
#[test]
fn unit_target_button_reads_zen_theme_id() {
    let button = ThemeButton::new(Some("mod-9".to_string()));
    assert_eq!(
        capture(InstallEventSource::Target(&button)),
        (
            "ZenModsMarketplace:InstallMod".to_string(),
            Some("mod-9".to_string())
        )
    );
}

// Branch: the target-button path with an ABSENT attribute — getAttribute
// returns null, so the modId rides null (None).
#[test]
fn unit_target_absent_attribute_yields_null_mod_id() {
    let button = ThemeButton::new(None);
    assert_eq!(
        capture(InstallEventSource::Target(&button)),
        ("ZenModsMarketplace:InstallMod".to_string(), None)
    );
}

// Behavioral: the bare ?? chain — the FIRST non-nullish wins; null /
// undefined fall through to the next field.
#[test]
fn behavioral_bare_chain_first_non_nullish_wins() {
    let cases: Vec<(Option<&str>, Option<&str>, Option<&str>, Option<&str>)> = vec![
        (Some("t"), Some("m"), Some("i"), Some("t")),
        (None, Some("m"), Some("i"), Some("m")),
        (None, None, Some("i"), Some("i")),
        (None, None, None, None),
    ];
    for (theme_id, mod_id, id, expected) in cases {
        let source = InstallEventSource::Bare {
            theme_id,
            mod_id,
            id,
        };
        assert_eq!(
            capture(source).1,
            expected.map(|s| s.to_string()),
            "chain themeId={theme_id:?} modId={mod_id:?} id={id:?}"
        );
    }
}

// Edge: an EMPTY themeId is NOT nullish — it WINS the ?? chain (rides
// VERBATIM, not skipped). This is the documented quirk.
#[test]
fn behavioral_bare_empty_theme_id_is_not_nullish() {
    let source = InstallEventSource::Bare {
        theme_id: Some(""),
        mod_id: Some("m"),
        id: Some("i"),
    };
    assert_eq!(capture(source).1, Some("".to_string()));
}

// Security: the bare ids are inert DATA — script/command-like values are
// carried verbatim into the payload, never executed.
#[test]
fn security_inert_ids_are_data_not_command() {
    let source = InstallEventSource::Bare {
        theme_id: None,
        mod_id: None,
        id: Some("<script>alert(1)</script>; rm -rf /"),
    };
    assert_eq!(
        capture(source).1,
        Some("<script>alert(1)</script>; rm -rf /".to_string())
    );
}
