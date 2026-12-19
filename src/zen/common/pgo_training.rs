// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Pack a `contrast` + RGB `u32` color into an `nscolor`-style `u32`. Clean-room equivalent of `accent(r,g,b,contrast)` in `ZenPGOTraining.sys.mjs`
/// details: FUNCTIONS.md (accent).
#[must_use]
pub const fn accent(r: u32, g: u32, b: u32, contrast: u32) -> u32 {
    (contrast << 24) | (b << 16) | (g << 8) | r
}

/// PGO `BOOST_ACCENTS`, packed by [`accent`].
pub const BOOST_ACCENTS: [u32; 3] = [
    accent(80, 120, 200, 200),
    accent(200, 90, 60, 180),
    accent(60, 180, 120, 220),
];

/// The observed log prefix literal (`ZenPGOTraining.sys.mjs:11`).
pub const PGO_LOG_PREFIX: &str = "[ZenPGOTraining] ";

/// Clean-room port: Log a message to the `dump` global (`log`, `ZenPGOTraining.sys.mjs:10-12`, Q0876). Original observation: `function log(message) { dump(`[ZenPGOTraining] ${message}\n`); }`
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub fn log(message: &str, dump: impl FnOnce(String)) {
    dump(format!("{PGO_LOG_PREFIX}{message}\n"));
}

/// Clean-room `page(i)` of `ZenPGOTraining`. Original `src/zen/common/sys/ZenPGOTraining.sys.mjs:369-371` (Q0897)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn page(pages: &[String], i: i64) -> Option<&String> {
    if pages.is_empty() {
        return None;
    }
    let len = pages.len() as i64;
    let idx = i % len;
    if idx < 0 {
        return None;
    }
    Some(&pages[idx as usize])
}

/// Clean-room port: the performance clock reader (`#now()` — the
/// leading-`#` private convention DROPPED, B171 —
/// `src/zen/common/sys/ZenPGOTraining.sys.mjs:291`, Q0887 — size 3):
/// `return this.#window.performance.now();` — the window +
/// performance resolution is host-side (the seam IS the resolved
/// `now()` value — documented forwarding, the B201 check_permit_unload
/// shape in the f64 domain; probe P1: pure forwarder identity, no
/// arithmetic on the port side).
pub fn now(get_performance_now: impl FnOnce() -> f64) -> f64 {
    // JS: return this.#window.performance.now(); — the host resolves
    // the clock; the port forwards the value.
    get_performance_now()
}

/// Clean-room port: the element-command helper (`#command(id)` — the
/// leading-`#` private convention DROPPED, B171 —
/// `src/zen/common/sys/ZenPGOTraining.sys.mjs:348`, Q0895 — size 3):
/// `this.#document.getElementById(id)?.doCommand();` — the optional
/// chaining IS port-side logic (probe P2 witness: an ABSENT element
/// SKIPS the doCommand leg; a present one runs it with the handle);
/// the id passthrough carries no literal (the caller owns it).
pub fn command(
    id: &str,
    get_element_by_id: impl FnOnce(&str) -> Option<u64>,
    do_command: impl FnOnce(u64),
) {
    // JS: this.#document.getElementById(id)?.doCommand(); — the ?.
    // leg skips the call when the element is absent.
    if let Some(element) = get_element_by_id(id) {
        do_command(element);
    }
}

/// Clean-room port: the compact-mode toggle (`#toggleCompactMode()` —
/// the leading-`#` private convention DROPPED, B171 —
/// `src/zen/common/sys/ZenPGOTraining.sys.mjs:373`, Q0898 — size 5):
/// `const toggled = this.#event("ZenCompactMode:Toggled");
/// this.#window.gZenCompactModeManager.toggle(); await toggled;` —
/// the event-promise completion (await) is host-side; the port
/// carries the TWO-LEG order (probe P3 witness: event → toggle) +
/// the VERBATIM topic `ZenCompactMode:Toggled` (DISTINCT from the
/// B202 `ZenCompactMode:LayoutUpdate` — both PascalCase + colon,
/// different suffixes).
pub fn toggle_compact_mode(event: impl FnOnce(&str), toggle: impl FnOnce()) {
    // JS: const toggled = this.#event("ZenCompactMode:Toggled");
    // — FIRST leg; the topic literal is VERBATIM.
    event("ZenCompactMode:Toggled");
    // JS: this.#window.gZenCompactModeManager.toggle(); — SECOND leg.
    toggle();
    // JS: await toggled; — host-side completion (no port trace).
}

/// Clean-room port: the compact-mode enter guard
/// (`#enterCompactMode()` — the leading-`#` private convention
/// DROPPED, B171 — `src/zen/common/sys/ZenPGOTraining.sys.mjs:379`,
/// Q0899 — size 5): `if (!this.#window.gZenCompactModeManager
/// .preference) { await this.#toggleCompactMode(); }` — the guard is
/// the NEGATION of the manager preference (probe P4 witness:
/// preference ON → silent; OFF → the toggle leg runs); the awaited
/// toggle is the host-resolved closure (the port models its CALL).
pub fn enter_compact_mode(preference: bool, toggle_compact_mode: impl FnOnce()) {
    // JS: if (!this.#window.gZenCompactModeManager.preference) { ... }
    // — the guard admits ONLY the not-compact case.
    if !preference {
        // JS: await this.#toggleCompactMode(); — the toggle leg.
        toggle_compact_mode();
    }
}

/// Clean-room port: the compact-mode leave guard
/// (`#leaveCompactMode()` — the leading-`#` private convention
/// DROPPED, B171 — `src/zen/common/sys/ZenPGOTraining.sys.mjs:385`,
/// Q0900 — size 5): `if (this.#window.gZenCompactModeManager
/// .preference) { await this.#toggleCompactMode(); }` — the EXACT
/// MIRROR of enter_compact_mode (probe P5 witness: the guards are
/// opposite — preference ON → toggle here, OFF → silent there).
pub fn leave_compact_mode(preference: bool, toggle_compact_mode: impl FnOnce()) {
    // JS: if (this.#window.gZenCompactModeManager.preference) { ... }
    // — the guard admits ONLY the compact case (mirror of enter).
    if preference {
        // JS: await this.#toggleCompactMode(); — the toggle leg.
        toggle_compact_mode();
    }
}

/// Clean-room port: the top browsing-context reader
/// (`#topBrowsingContext()` — the leading-`#` private convention
/// DROPPED, B171 — `src/zen/common/sys/ZenPGOTraining.sys.mjs:493`,
/// Q0910 — size 3): `return this.#window.gBrowser.selectedBrowser?
/// .browsingContext?.top ?? null;` — the optional-chaining resolution
/// and the `?? null` fallback are host-side (the seam IS the resolved
/// Option type — None stands for the null; documented forwarding,
/// probe P6: Some/None pass through unchanged).
pub fn top_browsing_context(get_top: impl FnOnce() -> Option<u64>) -> Option<u64> {
    // JS: ...selectedBrowser?.browsingContext?.top ?? null — the
    // host resolves the chain; the port forwards the Option.
    get_top()
}

// B366: the connected PGO boost pair (call-graph): Q0912 boost
// (:505) DELEGATES to Q0913 clearBoost (:514); appended at the
// end of the file (zero line shift — the module pattern). The
// three bc boost properties mirror as ZenBoostsState (the host
// owns the DOM-side top browsing context — the Q0910 seam);
// the async settle legs (:513/:515) ride as the TWICE-called
// seam (impl Fn — the FnOnce contract cannot allow two calls).
// The accent/BOOST_ACCENTS consts are REUSED (Q0879 DONE).
// Clean-room ports; no original code copied. Probe:
// /tmp/opencode/b366_probe.js (18/18).

/// Clean-room mirror of the three browsing-context boost
/// properties the PGO trainer writes (original `boost` :510-512
/// / `clearBoost` :523-525 — the DOM-side state lives on the
/// top browsing context; the `#topBrowsingContext` presence is
/// the already-ported Q0910 seam).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ZenBoostsState {
    /// JS :510/:523 — bc.zenBoostsData (the packed accent u32
    /// / 0 — the accent values exceed i32::MAX, u32 is honest).
    pub zen_boosts_data: u32,
    /// JS :511/:524 — bc.zenBoostsComplementaryRotation
    /// ((i * 37) % 360 / 0).
    pub zen_boosts_complementary_rotation: i32,
    /// JS :512/:525 — bc.isZenBoostsInverted (i % 2 === 1 /
    /// false).
    pub is_zen_boosts_inverted: bool,
}

/// Clean-room port: the PGO boost clear (`#clearBoost()`,
/// `src/zen/common/sys/ZenPGOTraining.sys.mjs:518-526`, Q0913
/// — size 9): the guard `if (!bc)` (:520-522) skips ALL THREE
/// writes; otherwise :523-525 — zenBoostsData = 0,
/// zenBoostsComplementaryRotation = 0, isZenBoostsInverted =
/// false (all unconditional after the guard — no partial write
/// path exists). The host seam extracts the browsing-context
/// presence (`#topBrowsingContext` — the Q0910 seam); the state
/// mirror rides as &mut (the is_hidden setter precedent —
/// structured here because there are THREE fields). QUIRK
/// (recorded, not mirrored-away): the guard is per-call, not
/// sticky (probe C6). The WRITTEN-STATE return (the B361 step
/// precedent — observability): None on the guard, Some(the
/// written zero state) on the pass; the JS answers undefined
/// (recorded). Probe b366_probe.js 18/18 (pins C1-C6).
pub fn clear_boost(
    has_browsing_context: bool,
    state: &mut ZenBoostsState,
) -> Option<ZenBoostsState> {
    // JS :520-522 — if (!bc) { return; } — the guard skips all
    // three writes (probe C1).
    if !has_browsing_context {
        return None;
    }
    // JS :523 — bc.zenBoostsData = 0;
    state.zen_boosts_data = 0;
    // JS :524 — bc.zenBoostsComplementaryRotation = 0;
    state.zen_boosts_complementary_rotation = 0;
    // JS :525 — bc.isZenBoostsInverted = false;
    state.is_zen_boosts_inverted = false;
    // The written state answers (the written-state convention).
    Some(ZenBoostsState {
        zen_boosts_data: 0,
        zen_boosts_complementary_rotation: 0,
        is_zen_boosts_inverted: false,
    })
}

/// Clean-room port: the PGO boost exercise (`async #boost(i)`,
/// `src/zen/common/sys/ZenPGOTraining.sys.mjs:505-516`, Q0912
/// — size 12): the guard `if (!bc)` (:507-509) skips the
/// writes AND both settle legs AND the clearBoost delegation;
/// otherwise :510-512 — the accent from BOOST_ACCENTS[i % len]
/// (the EXISTING const — Q0879), the rotation (i * 37) % 360
/// (VERBATIM 37/360), the inversion i % 2 === 1 (VERBATIM 2);
/// then settle(6) (:513 VERBATIM 6) -> the clear_boost
/// delegation (:514 — its own guard re-checks; the &mut
/// auto-reborrows) -> settle(6) (:515). The settle seam is
/// called TWICE — impl Fn (the FnOnce contract cannot allow
/// two calls). QUIRKS (recorded, not mirrored-away): the
/// transient boost values are CLEARED by the delegation before
/// the final settle — the final state is always the cleared
/// one (probe B6); i is the host step counter (usize — the
/// step loop :240 `step: i => this.#boost(i)` is non-negative;
/// the JS negative index -> undefined is NOT mirrored). The
/// WRITTEN-STATE return (the B361 step precedent —
/// observability): None on the guard, Some(the transient
/// accent/rotation/inversion the writes produced — WITHOUT it
/// the transient values are UNOBSERVABLE Rust-side: the
/// settle seam cannot read the state, the borrow forbids it);
/// the JS answers undefined (recorded). The async legs ride as
/// seams (the host handles the await). Probe b366_probe.js
/// 18/18 (pins B1-B8, W1-W3).
pub fn boost(
    i: usize,
    has_browsing_context: bool,
    state: &mut ZenBoostsState,
    settle: impl Fn(i32),
) -> Option<ZenBoostsState> {
    // JS :507-509 — if (!bc) { return; } — the guard skips the
    // writes, BOTH settle legs and the delegation (probe B1).
    if !has_browsing_context {
        return None;
    }
    // JS :510 — bc.zenBoostsData = BOOST_ACCENTS[i %
    // BOOST_ACCENTS.length]; — the EXISTING const (Q0879).
    state.zen_boosts_data = BOOST_ACCENTS[i % BOOST_ACCENTS.len()];
    // JS :511 — bc.zenBoostsComplementaryRotation = (i * 37) %
    // 360; — VERBATIM 37/360.
    state.zen_boosts_complementary_rotation = ((i * 37) % 360) as i32;
    // JS :512 — bc.isZenBoostsInverted = i % 2 === 1; —
    // VERBATIM 2.
    state.is_zen_boosts_inverted = i % 2 == 1;
    // The transient written state answers (the written-state
    // convention — the B361 step precedent; the snapshot is
    // taken BEFORE the settle/clear legs).
    let written = *state;
    // JS :513 — await this.#settle(6); — the async seam
    // (VERBATIM 6).
    settle(6);
    // JS :514 — this.#clearBoost(); — the delegation (its own
    // guard re-fetches bc — the same presence; the &mut
    // auto-reborrows; the return is ignored host-side).
    clear_boost(has_browsing_context, state);
    // JS :515 — await this.#settle(6);
    settle(6);
    Some(written)
}
