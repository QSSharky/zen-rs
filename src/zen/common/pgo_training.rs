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
