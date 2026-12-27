// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
//
// --- B362: the CROSS-MODULE PAIR part 2 (Q2593 —
//     ZenSpaceCreation.mjs; the space-creation file joins the
//     established spaces module — the add_swipe.rs /
//     spaces_swipe.rs class-name pattern: ZenSpaceCreation ->
//     space_creation; every other spaces file stays UNTOUCHED).

/// Clean-room port: the static command-ID list (`static get
/// elementsToDisable`, `src/zen/spaces/ZenSpaceCreation.mjs:27-36`,
/// Q2593 — size 10): SIX VERBATIM command IDs in the original
/// order (:29-34 — four `cmd_zen*` workspace/sidebar commands +
/// two `cmd_newNavigator*` tab commands). The JS `return [...]`
/// (:28) answers a FRESH mutable array on EVERY call — the port
/// mirrors with a fresh `Vec` (caller-owned; probe E3 pins the
/// mutation independence). The IDs are PORT-OWNED identifiers
/// (the B359 header-name precedent — identifiers, NOT Gecko
/// values; QUESTIONS.md record). The static convention is
/// DROPPED (B171 — free fn). Probe b362_probe.js 18/18 (pins
/// E1-E8).
#[must_use]
pub fn elements_to_disable() -> Vec<&'static str> {
    // JS :28-35 — return [ the six VERBATIM IDs ]; — the
    // order is part of the contract (probe E2).
    vec![
        "cmd_zenOpenWorkspacePanel",
        "cmd_zenOpenWorkspaceCreation",
        "cmd_zenOpenFolderCreation",
        "cmd_zenToggleSidebar",
        "cmd_newNavigatorTab",
        "cmd_newNavigatorTabNoEvent",
    ]
}

// ---- B373: the ZenSpaceCreation accessor + profile-popup family
// (ONE module: Q2595 workspaceId :79-81 + Q2596
// previousWorkspaceId :83-85 — the getAttribute pair; Q2609
// currentProfile setter :329-332 + Q2610 getter :334-336 — the
// B128 get/set pair; Q2611 onProfileCommand :338-340 + Q2613
// onProfilePopupCommand :358-369 — the popup flow). Appended at
// the end of the file (zero line shift). Clean-room ports; no
// original code copied. Probe: /tmp/opencode/b373_probe.js
// (29/29).

/// Clean-room `get workspaceId()`
/// (`src/zen/spaces/ZenSpaceCreation.mjs:79-81`, Q2595 — size
/// 3): the element attribute probe — `this.getAttribute
/// ("workspace-id")`; the attribute name is VERBATIM and lives
/// IN the port (the B115 literal precedent — the seam receives
/// it). The output is `Option<String>` — the JS getAttribute
/// answers null when the attribute is absent; the EMPTY-STRING
/// value is VALID (the presence distinction keeps — probe A4).
/// The sibling previous_workspace_id (below — the SAME shape,
/// name-only) and the consumers (disconnectedCallback /
/// handleZenWorkspacesChange — name-only) ride host-side. Probe
/// b373_probe.js 29/29 (pins A1-A5).
#[must_use]
pub fn workspace_id(get_attribute: impl FnOnce(&str) -> Option<String>) -> Option<String> {
    // JS :80 — return this.getAttribute("workspace-id"); — the
    // name VERBATIM (probe A1 name-capture).
    get_attribute("workspace-id")
}

/// Clean-room `get previousWorkspaceId()`
/// (`src/zen/spaces/ZenSpaceCreation.mjs:83-85`, Q2596 — size
/// 3): the element attribute probe — `this.getAttribute
/// ("previous-workspace-id")` — the SAME shape as workspace_id
/// (above — name-only), the attribute name VERBATIM (probe A3).
/// Probe b373_probe.js 29/29 (pins A3/A5).
#[must_use]
pub fn previous_workspace_id(get_attribute: impl FnOnce(&str) -> Option<String>) -> Option<String> {
    // JS :84 — return this.getAttribute("previous-workspace-id");
    // — the name VERBATIM (probe A3 name-capture).
    get_attribute("previous-workspace-id")
}

/// Clean-room `set currentProfile(profile)`
/// (`src/zen/spaces/ZenSpaceCreation.mjs:329-332`, Q2609 — size
/// 4): the label write (:330 — `this.inputProfile.label =
/// profile.name`; the inputProfile element is host-side, the
/// label write rides as the seam) THEN the `_profileId` write
/// (:331 — the INTERNAL state; the WRITTEN-STATE return: the
/// port answers the id, the host stores it — the B361
/// convention). NAMING (QUESTIONS B128 #25): the get/set pair
/// SHARES the canonical name «currentProfile» — the getter port
/// (below) occupies the free `current_profile` name, so the
/// setter takes the `set_` prefix (the set_active B128
/// precedent). The id domain: i64 (the observed callers pass
/// numbers — the default-profile call site in connectedCallback
/// (name-only) passes 0; the on_profile_popup_command leg
/// passes the parsed id). QUIRKS: id 0 is a VALID write (the
/// falsy trap — probe P2); the empty name is valid (:330
/// unconditional — probe P4). Probe b373_probe.js 29/29 (pins
/// P1-P4/P8).
pub fn set_current_profile(
    profile_name: &str,
    profile_id: i64,
    set_input_label: impl FnOnce(&str),
) -> i64 {
    // JS :330 — this.inputProfile.label = profile.name; — the
    // write FIRES FIRST (the order; probe P1).
    set_input_label(profile_name);
    // JS :331 — this._profileId = profile.id; — the WRITTEN
    // state answers the id (the host stores it; probe P7).
    profile_id
}

/// Clean-room `get currentProfile()`
/// (`src/zen/spaces/ZenSpaceCreation.mjs:334-336`, Q2610 — size
/// 3): the `_profileId` read (:335). NAMING (QUESTIONS B128
/// #25): the getter occupies the free canonical name
/// `current_profile`; the setter takes the `set_` prefix
/// (set_current_profile — above). The honest Rust shape is the
/// STORED-VALUE read (identity — the element state is host-side;
/// the B128 attribution note: the getter-port attribution is
/// the cosmetic artifact, the DONE honest). The `Option<i64>`
/// shape records the UNDEFINED-INITIALIZATION quirk: the field
/// has NO class initializer — it is undefined until the first
/// set_current_profile write (the consumer onCreateButtonCommand
/// (name-only) applies the `?? 0` fallback). Probe b373_probe.js
/// 29/29 (pins P5-P8 + the family round-trip P7).
#[must_use]
pub fn current_profile(stored_profile_id: Option<i64>) -> Option<i64> {
    // JS :335 — return this._profileId; — the stored value rides
    // through (the host owns the storage; None = the
    // undefined-initialization leg — probe P5).
    stored_profile_id
}

/// Clean-room `onProfileCommand(event)`
/// (`src/zen/spaces/ZenSpaceCreation.mjs:338-340`, Q2611 — size
/// 3): the popup opener — `this.profilesPopup.openPopup
/// (event.target, "after_start")` (:339). The anchor
/// (event.target) rides as u64 (host-extract — the library
/// openPopup precedent); the receiver (this.profilesPopup) is
/// implicit in the host closure (the B372 gBrowser.* precedent);
/// the position «after_start» is VERBATIM and lives IN the port
/// (the B115 literal precedent). Probe b373_probe.js 29/29 (pins
/// C1-C4).
pub fn on_profile_command(anchor: u64, open_popup: impl FnOnce(u64, &str)) {
    // JS :339 — this.profilesPopup.openPopup(event.target,
    // "after_start"); — the position VERBATIM (probe C1).
    open_popup(anchor, "after_start")
}

/// Clean-room `onProfilePopupCommand(event)`
/// (`src/zen/spaces/ZenSpaceCreation.mjs:358-369`, Q2613 — size
/// 12): the menu-item profile chooser — the get «
/// data-usercontextid» (:359-361) -> the parseInt seam -> the
/// isNaN guard (:362-364 — EARLY return, the setter SILENT) ->
/// the INTERNAL delegation to set_current_profile (:365-368 —
/// the B367 precedent; the written-state return propagates the
/// stored id). The parse seam: `parse_int: impl FnOnce(&str) ->
/// Option<i64>` (None = the JS NaN — the B371 parse_float-seam
/// precedent; the host runs the JS-faithful parser — the
/// little_window parse_int_10 IN-CRATE emulation is the REJECTED
/// alternative (the B098 ECMAScript-divergence lesson; the
/// radix-less «0x»-hex quirk rides on the host)). The attribute
/// absent: parseInt(null) = NaN — the absent leg rides as the
/// early return (the parse NEVER fires — probe C6; observable
/// identical). QUIRKS: «0» -> 0 FIRES the setter (isNaN(0) =
/// false — 0 is a VALID user-context id — the falsy trap, probe
/// C9); the empty string FIRES the parse but NaN-guards (probe
/// C8 — the C6 contrast). The item label (event.target.label)
/// rides as item_label (host-extract). Probe b373_probe.js 29/29
/// (pins C5-C13).
pub fn on_profile_popup_command(
    item_label: &str,
    get_attribute: impl FnOnce(&str) -> Option<String>,
    parse_int: impl FnOnce(&str) -> Option<i64>,
    set_input_label: impl FnOnce(&str),
) -> Option<i64> {
    // JS :359-361 — let userContextId = parseInt(
    // event.target.getAttribute("data-usercontextid")); — the
    // name VERBATIM; the absent leg short-circuits (the parse
    // never fires — probe C6).
    let raw = get_attribute("data-usercontextid");
    // JS :362-364 — if (isNaN(userContextId)) { return; } — the
    // guard: the None leg (the JS NaN — the absent attribute or
    // the unparseable string) EARLY-returns, the setter SILENT
    // (probe C7/C8; 0 is NOT NaN — probe C9 — the falsy trap).
    let user_context_id = raw.and_then(|s| parse_int(&s))?;
    // JS :365-368 — this.currentProfile = { id: userContextId,
    // name: event.target.label }; — the INTERNAL delegation (the
    // B367 precedent; the written-state return propagates —
    // probe C13).
    Some(set_current_profile(
        item_label,
        user_context_id,
        set_input_label,
    ))
}

// ---- B245: the ZenSpaceCreation duration getter (Q2598 —
//      src/zen/spaces/ZenSpaceCreation.mjs:99-104).

/// Clean-room port: the switch-duration getter (`get
/// #spaceSwitchDuration()`, `src/zen/spaces/ZenSpaceCreation.mjs:99-104`,
/// Q2598 — size 6; private getter → plain fn convention — the
/// B178/B373 accessor precedent): JS :100-103 — `return
/// (Services.prefs.getIntPref("zen.workspaces.switch-animation-duration") /
/// 1000);`. The SEAM is `get_int_pref: impl FnOnce(&str) -> i32` —
/// ARITY 1 (NO default argument — FAITHFUL to the JS call which
/// passes ONLY the name; the 2-arg migration_version precedent
/// ui_migration.rs:55 `get_int_pref: impl FnOnce(&str, i32) -> i32`
/// is DISCRIMINATED — probe P1.3 arity witness; the 1-arg shape
/// has the chrome.rs precedent + the B373 get_attribute shape in
/// THIS file). The pref literal (:101) is INLINE in the JS (no
/// named const there) — the port inlines it too (no new const
/// entity — the B243 "no new entities" discipline). The JS `/`
/// is FLOAT division (JS number = f64): 300 -> 0.3 seconds, NOT
/// integer 0 (probe P1.4; linearity witnesses P1.6); a NEGATIVE
/// pref passes through UNCLAMPED (no clamping in the JS — probe
/// P1.7). The consumers (:117/:138 — `duration:
/// this.#spaceSwitchDuration` in two motion.animate options) ride
/// HOST-SIDE; the port returns the VALUE only (the B235-B244
/// values-through-seams precedent). `Services` is a bare chrome
/// global (FFI-side — the ui_migration module-header precedent).
/// Probe b245_probe.js P1.1-P1.7 (7/7 first-run pure ASCII).
#[must_use]
pub fn space_switch_duration(get_int_pref: impl FnOnce(&str) -> i32) -> f64 {
    // JS :100-103 — return (Services.prefs.getIntPref(
    //     "zen.workspaces.switch-animation-duration") / 1000);
    // The `/` is FLOAT division (the JS number semantics) — the
    // port mirrors: cast to f64, then / 1000.0 (the literal value
    // 1000 VERBATIM).
    get_int_pref("zen.workspaces.switch-animation-duration") as f64 / 1000.0
}
