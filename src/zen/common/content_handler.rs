// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Opaque carrier for the `linkData` input/output pair.
///
/// Original `src/zen/common/actors/ZenContentHandlerParent.sys.mjs:59-61`:
/// `#linkData({ url, triggeringPrincipal }) { return { url, triggeringPrincipal }; }`
/// — the unit destructures two fields and repacks them into a new object
/// without reading either member. Both fields are modeled as opaque `u64`
/// handles (the unit reads no members — `DownloadStringArgs` precedent):
/// the URL is host-side data and the principal a host object; their shapes
/// stay with the host. Derived `Copy` so carriers compare in tests without
/// lifetime plumbing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContentHandlerLink {
    pub url: u64,
    pub triggering_principal: u64,
}

/// Clean-room `linkData(link)`. Original `src/zen/common/actors/ZenContentHandlerParent.sys.mjs:59-61` (Q0690)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn link_data(input: ContentHandlerLink) -> ContentHandlerLink {
    ContentHandlerLink {
        url: input.url,
        triggering_principal: input.triggering_principal,
    }
}

// ---------------------------------------------------------------------------
// Child actor side (B308): ZenContentHandlerChild.sys.mjs — the link
// activation cluster (Q0698/Q0700). The parent side above stays untouched.
// ---------------------------------------------------------------------------

/// The verbatim modifier-name list — `ZenContentHandlerChild.sys.mjs:36`:
/// `const MODIFIERS = ["ctrl", "alt", "shift", "meta"];` — the validation
/// vocabulary of `modifiersMatch` and the iteration order of its final
/// `every` (:53).
const MODIFIERS: [&str; 4] = ["ctrl", "alt", "shift", "meta"];

/// The verbatim link-action table — `ZenContentHandlerChild.sys.mjs:21-34`:
/// three `{message, modifiersPref}` pairs in source order (the `find` order
/// of Q0700 — glance BEFORE split BEFORE little-window).
const LINK_ACTIONS: [(&str, &str); 3] = [
    (
        "ZenContentHandler:OpenGlance",
        "zen.glance.activation-method",
    ),
    (
        "ZenContentHandler:OpenSplit",
        "zen.splitView.link-activation-method",
    ),
    (
        "ZenContentHandler:OpenLittleWindow",
        "zen.little-window.link-activation-method",
    ),
];

/// Carrier for the four modifier-key reads — the dynamic
/// `event[`${name}Key`]` access (:53) over the closed MODIFIERS vocabulary:
/// `ctrlKey`, `altKey`, `shiftKey`, `metaKey`. The event object itself is
/// host state; the four booleans are the complete observed read-shape
/// (probe b308_probe.js 45/45). Derived `Copy` so tests compare without
/// lifetime plumbing (ContentHandlerLink precedent).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EventModifiers {
    pub ctrl_key: bool,
    pub alt_key: bool,
    pub shift_key: bool,
    pub meta_key: bool,
}

/// Clean-room port: The modifier-pref predicate (`modifiersMatch`,
/// `src/zen/common/actors/ZenContentHandlerChild.sys.mjs:43-54`, Q0698 —
/// size 12, SYNC, PURE: no DOM reads beyond the four carrier booleans, no
/// FFI; the `ACCEL` module constant (:37 — `AppConstants.platform == "macosx"
/// ? "meta" : "ctrl"`) is HOST STATE and arrives as the `accel` parameter).
/// QUIRKS (probe b308_probe.js 45/45): (1) the DEAD GUARD `!wanted.size`
/// (:50) NEVER fires — `"".split("+")` yields ONE empty token, so the set
/// always has >= 1 member; the empty-pref path falls through to the
/// validation, where `""` is not a MODIFIERS member → false (probe P6);
/// (2) each token is trimmed THEN lowercased BEFORE the accel
/// substitution (:47-48 — `" ACCEL "` -> `"accel"` -> the accel param);
/// (3) the accel substitution replaces the whole token with the host
/// value (:48) — a compound host value (`"ctrl+alt"`) lands as ONE invalid
/// token → false (probe P17b); (4) Set semantics dedupe (`"ctrl+ctrl"` ->
/// `{ctrl}`, probe P5); (5) validation: ANY token outside MODIFIERS fails
/// the whole pref (`"ctrl+foo"`, `"ctrl+"`, probe P7/P8); (6) the final
/// `every` (:53) demands EXACT equality in BOTH directions — an event key
/// true outside the wanted set fails, a wanted member false in the event
/// fails (probe P1/P10); (7) the JS `==` compares booleans to booleans —
/// no coercion in the domain (the four event keys are always defined on
/// mouse/keyboard events — host contract); (8) the MODIFIERS iteration
/// order ctrl → alt → shift → meta short-circuits — unobservable in a
/// pure port. The pref token order is irrelevant (Set — probe P9c).
#[must_use]
pub fn modifiers_match(event: &EventModifiers, pref: &str, accel: &str) -> bool {
    // JS: const wanted = new Set(pref.split("+").map(trim).map(lower).map(accel));
    let mut wanted: Vec<String> = Vec::new();
    for token in pref.split('+') {
        // JS: .map(name => name.trim().toLowerCase()) (:47)
        let name = token.trim().to_lowercase();
        // JS: .map(name => (name == "accel" ? ACCEL : name)) (:48 — the
        //     host-state substitution)
        let name = if name == "accel" { accel } else { &name };
        // JS: new Set(...) — dedup semantics.
        if !wanted.iter().any(|w| w.as_str() == name) {
            wanted.push(name.to_string());
        }
    }
    // JS: if (!wanted.size || [...wanted].some(name => !MODIFIERS.includes(name)))
    //     return false; (:50-52 — the size guard is DEAD: split >= 1 token)
    if wanted.is_empty()
        || wanted
            .iter()
            .any(|name| !MODIFIERS.contains(&name.as_str()))
    {
        return false;
    }
    // JS: return MODIFIERS.every(name => event[`${name}Key`] == wanted.has(name));
    //     (:53 — the dynamic key read over the closed vocabulary)
    MODIFIERS.iter().all(|name| {
        let key_value = match *name {
            "ctrl" => event.ctrl_key,
            "alt" => event.alt_key,
            "shift" => event.shift_key,
            "meta" => event.meta_key,
            // The vocabulary is closed (4 literals) — this arm is unreachable
            // in the domain; `false` keeps the port panic-free.
            _ => false,
        };
        key_value == wanted.iter().any(|w| w.as_str() == *name)
    })
}

/// Clean-room port: The link-action lookup (`actionForEvent`,
/// `src/zen/common/actors/ZenContentHandlerChild.sys.mjs:67-74`, Q0700 —
/// size 8). Consumes the ported `modifiers_match` (Q0698) over the
/// VERBATIM LINK_ACTIONS table. QUIRKS (probe b308_probe.js 45/45):
/// (1) `find` SHORT-CIRCUITS — the get-pref seam is called exactly
/// `first-match-index + 1` times, or 3 times when nothing matches
/// (probe P11b/P11d/P12b); (2) the table order decides ties — glance
/// BEFORE split BEFORE little-window (probe P13); (3) the seam mirrors
/// `Services.prefs.getStringPref(action.modifiersPref, "")` (:71) — the
/// `""` default is VERBATIM at the call site; (4) no match → JS
/// `undefined` → Rust `None`. The returned record mirrors the JS action
/// object `{message, modifiersPref}` as a `&'static str` pair (the table
/// is a const — no allocation, no lifetime plumbing).
#[must_use]
pub fn action_for_event(
    event: &EventModifiers,
    accel: &str,
    get_string_pref: impl Fn(&str, &str) -> String,
) -> Option<(&'static str, &'static str)> {
    // JS: return LINK_ACTIONS.find(action => modifiersMatch(event,
    //       Services.prefs.getStringPref(action.modifiersPref, "")));
    for (message, modifiers_pref) in LINK_ACTIONS.iter() {
        // JS: getStringPref(action.modifiersPref, "") — the "" default.
        let pref = get_string_pref(modifiers_pref, "");
        if modifiers_match(event, &pref, accel) {
            // JS: find returns the FIRST matching action object.
            return Some((*message, *modifiers_pref));
        }
    }
    // JS: find with no match → undefined.
    None
}
