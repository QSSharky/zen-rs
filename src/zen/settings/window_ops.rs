// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
//
// --- B361: the CROSS-MODULE PAIR part 1 (Q2175 —
//     ZenSettingsWindow.mjs; the window-operations file joins
//     the established settings module — the B359 client_ops /
//     B360 links_ops precedent: the lib.rs ZenSettings struct +
//     its named-list exports, links_ops and mods_update stay
//     UNTOUCHED).

/// Carrier for the committed control value: the JS
/// `this.value` domain DIVERGES (string | boolean) — the enum
/// tags the variant (QUESTIONS.md record). The `Undefined`
/// variant models the JS `undefined` assignment of the
/// missing-prefOff leg (:99-100).
#[derive(Clone, Debug, PartialEq)]
pub enum CommittedValue {
    /// A text value (the element value, the dataset prefOn or
    /// the dataset prefOff — the JS string side).
    Text(String),
    /// A boolean value (the pressed state — the JS boolean
    /// side of the domain).
    Flag(bool),
    /// The JS `undefined` — pressed-false with the prefOn
    /// dataset key present but the prefOff key MISSING
    /// (:99-100 — QUIRK, recorded, NOT fixed).
    Undefined,
}

/// Clean-room port: the three-branch control-value selection
/// (`commit`, `src/zen/settings/ZenSettingsWindow.mjs:93-104`,
/// Q2175 — size 12): the non-toggle leg (:95-97) writes the
/// element value; the toggle-with-prefOn leg (:98-100) writes
/// the pressed-true dataset prefOn or the dataset prefOff
/// (MISSING prefOff -> the JS `undefined` — the port's
/// `Undefined` variant, the None seam); the plain-toggle leg
/// (:101-103) writes the pressed boolean. The JS mutates
/// `this.value` — the port RETURNS the written value
/// (written-state convention). The legs ride the HOST seams
/// (the port never reads the element or the dataset):
/// `is_toggle`/`pressed` booleans, `element_value`/`pref_on`
/// strings, `dataset_has_pref_on` the `"prefOn" in element.dataset`
/// guard, `pref_off: Option<&str>` the missing-key leg. QUIRK
/// (pinned by probe b361_probe.js M8, not fixed): an EMPTY
/// prefOn is a REAL value — `Text("")`, NOT `Undefined` (the
/// empty string and the missing key are distinct legs).
/// COLLISION DISCIPLINE (rule 17 + B122 lesson): the queue
/// name `commit` occurs x5 (this row + four ZenWelcome
/// sisters Q3181/Q3187/Q3190/Q3192) — the canonical name rides
/// the queue HEAD (this row, :93); the sisters' DOM bodies
/// never confirm against this pure selector (body similarity
/// far below the 0.60 threshold — QUESTIONS.md record). The
/// `#`-private-free method convention is DROPPED (B171). Probe
/// b361_probe.js 21/21 (pins M1-M10).
#[must_use]
pub fn commit(
    is_toggle: bool,
    element_value: &str,
    dataset_has_pref_on: bool,
    pressed: bool,
    pref_on: &str,
    pref_off: Option<&str>,
) -> CommittedValue {
    // JS :95-97 — if (!this.isToggle) { this.value =
    // element.value; }
    if !is_toggle {
        return CommittedValue::Text(element_value.to_string());
    }
    // JS :98-100 — else if ("prefOn" in element.dataset) {
    // this.value = element.pressed ? element.dataset.prefOn :
    // element.dataset.prefOff; } — the missing prefOff assigns
    // the JS undefined (the None seam leg).
    if dataset_has_pref_on {
        if pressed {
            return CommittedValue::Text(pref_on.to_string());
        }
        return match pref_off {
            Some(off) => CommittedValue::Text(off.to_string()),
            None => CommittedValue::Undefined,
        };
    }
    // JS :101-103 — else { this.value = element.pressed; }
    CommittedValue::Flag(pressed)
}
