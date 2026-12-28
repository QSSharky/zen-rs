// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

// --- Q1666: disconnectedCallback (ZenLibrarySearchSection.mjs:98) ---

/// Clean-room port: the element-disconnector
/// (`disconnectedCallback()` —
/// `src/zen/library/sections/ZenLibrarySearchSection.mjs:98-106`,
/// Q1666 — size 9): FOUR legs in order — the super host-chained base
/// leg, then the OPTIONAL debounce chain (`if (this.#searchDebounce)`
/// — None skips BOTH the clear and the nullify-deb legs: the nullify
/// leg lives INSIDE the guard), then the OPTIONAL observer chain
/// (`this.#sentinelObserver?.disconnect()` — None skips ONLY the
/// disconnect leg), then the UNCONDITIONAL `= null` observer write.
/// QUIRK (the Q1683 contrast): the Q1683 picker nullify was
/// UNCONDITIONAL — here the debounce nullify is INSIDE the guard,
/// while the observer nullify is unconditional (the `?.` chain guards
/// ONLY the disconnect). The handles ride VERBATIM. Legs: 2 (no
/// handles) / 3 (debounce only) / 4 (observer only) / 5 (both)
/// (probe b267_probe.js D1-D6 witnesses).
pub fn disconnected_callback(
    super_disconnected: impl FnOnce(),
    debounce: Option<u64>,
    clear_timer: impl FnOnce(u64),
    nullify_debounce: impl FnOnce(),
    observer: Option<u64>,
    disconnect_observer: impl FnOnce(u64),
    nullify_observer: impl FnOnce(),
) {
    // JS: super.disconnectedCallback(); — the base-class leg.
    super_disconnected();
    // JS: if (this.#searchDebounce) { clearTimeout(this.#searchDebounce);
    //     this.#searchDebounce = null; } — BOTH legs INSIDE the guard
    //     (the Q1683 contrast: there the nullify was unconditional).
    if let Some(handle) = debounce {
        // JS: the handle rides VERBATIM (probe D5).
        clear_timer(handle);
        nullify_debounce();
    }
    // JS: this.#sentinelObserver?.disconnect(); — the OPTIONAL chain:
    //     None skips ONLY this leg (probe D3).
    if let Some(handle) = observer {
        disconnect_observer(handle);
    }
    // JS: this.#sentinelObserver = null; — the UNCONDITIONAL write
    //     (probe D4 witness — fires even for a None observer).
    nullify_observer();
}

// --- Q1669: onSearchInput (ZenLibrarySearchSection.mjs:146) ---

/// The SEARCH_DEBOUNCE_MS delay — the port-owned literal (the
/// original `const SEARCH_DEBOUNCE_MS = 250;` — `:8`; the B227
/// VERBATIM precedent).
pub const SEARCH_DEBOUNCE_MS: u64 = 250;

/// The recorded commit decision for the debounce-timer callback body
/// (host-side timing — B239): the host nullifies its own handle on
/// fire, then applies this decision (write + notify when `differs`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchInputCommit {
    /// The trimmed candidate — `value.trim()` (probe S5/S7/S8).
    /// QUIRK: the JS trim ALSO strips U+FEFF; the Rust `str::trim`
    /// does not — the ASCII probes are identical (recorded NOT fixed).
    pub query: String,
    /// The `query !== this.searchQuery` guard result — true = the host
    /// writes searchQuery + calls onSearchChanged(). QUIRK: the JS
    /// reads the field at FIRE time; the port pins the decision at
    /// CALL time (the host may re-evaluate with the recorded query).
    pub differs: bool,
}

/// The recorded debounce interaction (the timer mechanics — HOST-side,
/// B239): the host clears the previous handle (when recorded),
/// schedules the timer with the recorded delay, and on fire applies
/// the commit (nullify the handle, then the conditional
/// write/notify).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchInputDebounce {
    /// The previous timer handle to clearTimeout — None = no pending
    /// timer (the falsy guard — the clear leg is skipped).
    pub clear_prev: Option<u64>,
    /// The delay — SEARCH_DEBOUNCE_MS VERBATIM (probe S3).
    pub delay_ms: u64,
    /// The timer-callback-body decision (probe S4-S10).
    pub commit: SearchInputCommit,
}

/// Clean-room port: the debounced search-input handler
/// (`#onSearchInput(event)` —
/// `src/zen/library/sections/ZenLibrarySearchSection.mjs:146-158`,
/// Q1669 — size 14, SYNC entry, ASYNC commit): the conditional
/// previous-timer clear, then the schedule leg (SEARCH_DEBOUNCE_MS =
/// 250 VERBATIM), then the commit decision (the trim + the strict
/// `!==` guard — CASE-SENSITIVE). The setTimeout mechanics are
/// HOST-SIDE (B239 — the descriptor RECORDS the interaction; the
/// decision-6 philosophy: the port builds the descriptor, the host
/// wires the timer). Legs recorded: clear_prev / delay_ms / commit
/// (probe b267_probe.js S1-S10 + P1 witnesses).
#[must_use]
pub fn on_search_input(
    value: &str,
    current_query: &str,
    prev_debounce: Option<u64>,
) -> SearchInputDebounce {
    // JS: if (this.#searchDebounce) { clearTimeout(this.#searchDebounce); }
    // — the Option ITSELF carries the falsy guard (None = skip the leg).
    // JS: this.#searchDebounce = setTimeout(() => { ... }, SEARCH_DEBOUNCE_MS);
    // — the callback body is HOST-SIDE (B239); the decision is recorded:
    // JS: this.#searchDebounce = null; (the host nullifies on fire)
    // JS: const query = value.trim();
    let query = value.trim();
    // JS: if (query !== this.searchQuery) { this.searchQuery = query;
    //     this.onSearchChanged(); } — the STRICT !== (case-sensitive).
    let differs = query != current_query;
    SearchInputDebounce {
        clear_prev: prev_debounce,
        delay_ms: SEARCH_DEBOUNCE_MS,
        commit: SearchInputCommit {
            query: query.to_string(),
            differs,
        },
    }
}

// --- Q1677: onEscape (ZenLibrarySearchSection.mjs:269) ---

/// Clean-room port: the escape handler (`onEscape()` —
/// `src/zen/library/sections/ZenLibrarySearchSection.mjs:269-275`,
/// Q1677 — size 7): the `!this.filtersOpen` guard → `return false`
/// (0 legs); else the PLAIN `this.filtersOpen = false` write via seam
/// → `return true` (1 leg). The Q1700 shape MIRROR — but the SEARCH
/// family writes the field PLAINLY (no in-family close leg — the
/// Q1700 `#closeForm()` contrast). The filtersOpen field rides as a
/// PLAIN truthiness argument (the B236/B238 family — undefined/null/
/// false map to false host-side). The RETURN carries the JS bool
/// VERBATIM (probe b267_probe.js E1-E4 witnesses).
pub fn on_escape(filters_open: bool, write_filters_open: impl FnOnce(bool)) -> bool {
    // JS: if (!this.filtersOpen) { return false; }
    if !filters_open {
        return false;
    }
    // JS: this.filtersOpen = false; — the PLAIN host-side write (the
    // seam records the leg; the value false rides VERBATIM).
    write_filters_open(false);
    // JS: return true;
    true
}

// --- Q1678: onLibraryOpened (ZenLibrarySearchSection.mjs:278) ---

/// Clean-room port: the library-opened hook (`async onLibraryOpened()`
/// — `src/zen/library/sections/ZenLibrarySearchSection.mjs:278-281`,
/// Q1678 — size 4): TWO legs in order — the `await this.updateComplete`
/// leg (HOST-SIDE async — the port records the ORDER; the await
/// semantics are the host's) then the `this.focusSearch()` leg. NO
/// super leg (the Q1687 contrast — that hook chains the base first).
/// The focus target is host-side (`this.focusSearch()` reads the
/// shadow-DOM input itself — `:284-286`). Legs: 2 (probe b267_probe.js
/// O1-O3 witnesses).
pub fn on_library_opened(await_update_complete: impl FnOnce(), focus_search: impl FnOnce()) {
    // JS: await this.updateComplete; — the host awaits (the order recorded).
    await_update_complete();
    // JS: this.focusSearch();
    focus_search();
}
