// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

// --- B243: the ZenLittleWindow.sys.mjs SERVICE-side ports (Q1778 —
//     ZenLittleWindow.sys.mjs); the FIRST home for this file's ports
//     — the chrome.rs precedent (B239/B240/B241/B242) is the Chrome.mjs
//     UI side; the sys.mjs service side (class nsZenLittleWindowService,
//     singleton ZenLittleWindow) gets its own module — the lib.rs
//     scaffolding KEPT UNTOUCHED (B178 — the mock methods are NOT the
//     ports; the state rides VALUES through the seams, the B235-B242
//     precedent). The getSpaces port below is the PROVIDER consumed by
//     the B241 open-in-space UI pair (update_open_label / fill_spaces_popup
//     — chrome.rs :973/:1034 — which recorded the getSpaces ambient call
//     host-side, B173); the family triangle closes: consumers (B241) +
//     provider (B243). REJECTED/DEFERRED from the slice at triage:
//     isLittleWindow Q1774 (:74 s5 — zero-logic host-fold: the whole
//     !!aWindow?.document?.documentElement.hasAttribute(attr) chain is
//     host-extractable — the B239 rejection class, the same reason
//     isOwnDownload Q1786 was rejected at B241), openInRegularWindow
//     Q1780 (:304 s4) / promiseRegularWindow Q1781 (:309 s5) /
//     openSpacesWindow Q1782 (:322 s7) — ASYNC await (B224 standing
//     deferral), open Q1775 (:101 s60) / positionAtPointer Q1777 (:188
//     s41) / openInSpace Q1779 (:254 s43 — B241-deferred) — size > 20.

/// Clean-room port: the spaces provider (`getSpaces()`, `src/zen/
/// little-window/ZenLittleWindow.sys.mjs:236-243`, Q1778 — size 8;
/// public service method → plain fn convention — the B178 scaffolding
/// precedent, lib.rs untouched): JS :237 `const spaces =
/// lazy.ZenSessionStore.getClonedSpaces()` — the AMBIENT lazy getter,
/// HOST-SIDE (B173); the uuid list rides as DATA (the B241
/// fill_spaces_popup precedent — the host fetches FIRST, then the
/// port triggers the pref read — the order is preserved); JS :238
/// `const activeId = Services.prefs.getStringPref("zen.workspaces.active",
/// "")` — the VERBATIM literals ride the PORT (the hidden_tabs
/// precedent — zen_library.rs:229 `get_string_pref: impl FnOnce(&str,
/// &str) -> String`; the read itself is the seam); JS :240
/// `active: spaces.find(space => space.uuid == activeId) ?? spaces[0]
/// ?? null` — find = the FIRST match (position); the LOOSE == on two
/// STRING-typed operands (uuid: string; getStringPref: string)
/// collapses to string equality — case-sensitive, and "" == "" MATCHES
/// (the empty-uuid-vs-pref-default witness, probe P1.5); the ?? fold
/// is THREE-way (found ?? spaces[0] ?? null) → the port returns the
/// ACTIVE-INDEX DECISION `Option<usize>` — Some(idx) → 0 <= idx < len
/// (the find index, or 0 when the list is non-empty and find missed);
/// None ONLY for the empty list (both find and spaces[0] undefined →
/// null — the pref value is IRRELEVANT there, probe P1.3). The carrier
/// `{active, spaces}` is assembled HOST-SIDE — the port NEVER builds
/// Space objects (the B235-B242 values-through-seams precedent).
/// Duplicate uuids → the FIRST index (find semantics, probe P1.7).
/// The provider consumed by the B241 pair (update_open_label /
/// fill_spaces_popup — the host wires get_cloned_spaces → uuids data →
/// this port). Probe b243_probe.js P1.1-P1.7.
pub fn get_spaces(
    space_uuids: &[String],
    get_string_pref: impl FnOnce(&str, &str) -> String,
) -> Option<usize> {
    // JS :238 — const activeId = Services.prefs.getStringPref(
    //     "zen.workspaces.active", "");
    // The VERBATIM literals ride the port (the hidden_tabs precedent).
    let active_id = get_string_pref("zen.workspaces.active", "");
    // JS :240 — active: spaces.find(space => space.uuid == activeId)
    //     ?? spaces[0] ?? null
    // find = FIRST match; the LOOSE == on string-typed operands
    // collapses to string equality (recorded quirk).
    let found = space_uuids.iter().position(|uuid| uuid == &active_id);
    // ?? fold THREE ways: found ?? spaces[0] ?? null —
    // found Some -> that index; found None + non-empty -> 0 (the
    // spaces[0] leg); empty list -> None (the null leg). Eager `or`
    // (the then_some value is trivial — the clippy or_fun_call class
    // stays away).
    found.or((!space_uuids.is_empty()).then_some(0))
}
