// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
//
// --- B360: the CROSS-MODULE PAIR part 2 (Q2246 —
//     ZenSettingsLinks.mjs; the links-operations file joins the
//     established settings module — the B359 client_ops
//     precedent: the lib.rs ZenSettings struct + its named-list
//     exports stay UNTOUCHED; the mods_update domain stays
//     UNTOUCHED).

/// Clean-room port: the shortcut display string (static
/// `triggerDisplay`, `src/zen/settings/sections/
/// ZenSettingsLinks.mjs:67-82`, Q2246 — size 16): the value
/// splits on "+" (:69), each key trims + lowercases (:70), the
/// "accel" key substitutes to kAccel (:71 — the :28 derivation:
/// the host `is_mac` seam picks "meta"/"ctrl"), an UNKNOWN key
/// answers None (:72-74 — the JS null), the single-"shift" case
/// answers "Shift" in LATIN letters on BOTH platforms (:75-77 —
/// VERBATIM, not the Mac glyph), and the rest filters the
/// MODIFIER-ORDER map (ctrl, alt, shift, meta — the INPUT order
/// is irrelevant, :78-80) + joins with the platform separator
/// (:81 — the Mac side is EMPTY: the glyphs concatenate). The
/// modifier map is the PORT-OWNED local constant (:29-31 — a
/// local constant, not a Gecko value: the B178 host-injection
/// precedent covers Gecko values only; the B359
/// MAX_CACHE_ENTRIES precedent applies) — the MAC glyphs ride
/// the ESCAPE form (U+2303/U+2325/U+21E7/U+2318 — the B357
/// U+00B7 deepscan lesson; the literals never appear in the
/// source). QUIRK (recorded in FINDINGS, NOT mirrored): the JS
/// `in` guard (:73) includes the PROTOTYPE chain ("constructor"/
/// "toString"/"__proto__" would pass the guard and answer the
/// EMPTY join ""); the port's guard is OWN-KEYS membership — an
/// unrealistic domain for shortcut strings, the divergence
/// recorded (probe b360_probe.js T13 pins the port semantics).
/// The `is_mac` leg rides the HOST seam (the original `kIsMac`
/// = the Services.appinfo OS check — the port never touches
/// Services). The static convention is DROPPED (B171 — free fn).
/// Probe b360_probe.js 27/27 (pins T1-T14).
#[must_use]
pub fn trigger_display(value: &str, is_mac: bool) -> Option<String> {
    // JS :71 + :28 — kAccel: the accel substitution target
    // (the host seam picks the platform).
    let accel = if is_mac { "meta" } else { "ctrl" };
    // JS :69-71 — split("+") -> per-key trim + toLowerCase ->
    // the accel substitution (the loose == on strings is the
    // strict equality — probe T5/T6/T7/T8).
    let keys: Vec<String> = value
        .split('+')
        .map(|key| key.trim().to_lowercase())
        .map(|key| {
            if key == "accel" {
                accel.to_string()
            } else {
                key
            }
        })
        .collect();
    // JS :29-31 — kModifierNames (the port-owned constant; the
    // MAC glyphs ride the ESCAPE form — the deepscan lesson).
    let modifier_names: [(&str, &str); 4] = if is_mac {
        [
            ("ctrl", "\u{2303}"),
            ("alt", "\u{2325}"),
            ("shift", "\u{21e7}"),
            ("meta", "\u{2318}"),
        ]
    } else {
        [
            ("ctrl", "Ctrl"),
            ("alt", "Alt"),
            ("shift", "Shift"),
            ("meta", "Meta"),
        ]
    };
    // JS :72-74 — the some-guard: an unknown key answers None
    // (the port guard is OWN-KEYS — the prototype-chain quirk
    // recorded, probe T13).
    if keys
        .iter()
        .any(|key| !modifier_names.iter().any(|(id, _)| id == key))
    {
        return None;
    }
    // JS :75-77 — the single-shift special case: "Shift" in
    // LATIN letters on BOTH platforms (probe T1/T2).
    if keys.len() == 1 && keys[0] == "shift" {
        return Some("Shift".to_string());
    }
    // JS :78-81 — the map-order filter (ctrl, alt, shift, meta)
    // + the join (the Mac separator is EMPTY — the glyphs
    // concatenate — probe T3/T4/T11/T12).
    let parts: Vec<&str> = modifier_names
        .iter()
        .filter(|(id, _)| keys.iter().any(|key| key == id))
        .map(|(_, name)| *name)
        .collect();
    Some(parts.join(if is_mac { "" } else { "+" }))
}

// --- B363: Q2244 onPaneShown (ZenSettingsLinks.mjs:45) ---

/// Clean-room port: the settings-links pane dispatcher
/// (`onPaneShown(pane)`,
/// `src/zen/settings/sections/ZenSettingsLinks.mjs:45-49`,
/// Q2244 — size 5): the VERBATIM pane-id "links" (:46) gates
/// the `#updateLinks()` seam — the == comparison on strings
/// is EXACT (case-SENSITIVE, NO trim, NO contains — probes
/// P4/P5/P6); every other pane answers silently. The host
/// captures the update leg in the closure (host-extract
/// convention; the `#updateLinks` DOM body stays host-side).
/// FAMILY: the ShortcutsSection sister (Q2260 — name-only
/// per the B348 discipline; DIVERGENT body — it calls
/// `#stopRecording()` FIRST and gates on "shortcuts"; this
/// position is the QUEUE HEAD (`:896` < `:897`) — the
/// canonical name rides HERE, the B361 commit precedent).
/// The trait default hook `ZenSettingsSection::on_pane_shown`
/// (settings/lib.rs) is a DIFFERENT Rust namespace — no glob
/// collision (verified). Probe b363_probe.js 18/18 (pins
/// P1-P8).
pub fn on_pane_shown(pane: &str, update_links: impl FnOnce()) {
    // JS :46-48 — if (pane == "links") { this.#updateLinks(); }
    if pane == "links" {
        update_links();
    }
}
