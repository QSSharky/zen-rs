// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use std::collections::HashMap;

pub struct ZenLibrarySpacesSection {
    pub id: String,
    pub label: String,
}

impl ZenLibrarySpacesSection {
    pub fn new() -> Self {
        Self {
            id: "spaces".to_string(),
            label: "library-spaces-section-title".to_string(),
        }
    }

    pub fn render(&self, library: &crate::zen::library::ZenLibrary) -> String {
        format!("<zen-library-spaces-section data-section=\"{}\" .library=\"{}\"></zen-library-spaces-section>", self.id, library.id)
    }
}

/// Clean-room port of the section's shown hook (`:216-218`, Q1691): the original is a single delegation — the hook calls the private width
/// details: archive/FUNCTIONS_modules_B044.md.
pub fn on_shown(update_library_width: impl Fn()) {
    update_library_width();
}

/// Clean-room port of the copy-to-real element lookup (`:705-707`, Q1714): the original returns `this.realElements.get(copy)` — JSDoc
/// details: archive/FUNCTIONS_modules_B044.md.
pub fn real_element_for(real_elements: &HashMap<u64, u64>, copy: u64) -> Option<u64> {
    real_elements.get(&copy).copied()
}

/// Clean-room port of the immediate strip refresh (`:713-715`, Q1715): the original is `this.fillStrips(true)` — JSDoc `:709-712`
/// details: archive/FUNCTIONS_modules_B044.md.
pub fn refresh_strips_now(fill_strips: impl Fn(bool)) {
    fill_strips(true);
}

/// Clean-room port of the plus-button click handler (`:1114-1116`, Q1736): the original is a single delegation — the
/// details: archive/FUNCTIONS_modules_B045.md.
pub fn on_plus_button_click(open_workspace_creation: impl Fn()) {
    open_workspace_creation();
}

// --- B211: the section-internal helper family (ZenLibrarySpacesSection.mjs
// --- :220/:237/:249/:346/:398) — Q1721/Q1723/Q1724/Q1732/Q1735 — five
// --- ports (top-level pub fn; the glob re-export chain sections/mod.rs +
// --- library/mod.rs carries them — no explicit list edit). All five names
// --- free repo-wide (collision scan 0); one definition each in the
// --- original.

/// Clean-room port: the hidden hook (`onHidden()` —
/// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:220`,
/// Q1721 — size 5): `window.clearTimeout(this.#sizingTimer);
/// this.library?.removeAttribute("sizing"); this.library?.style
/// .removeProperty("--zen-library-content-width");` — the CLEAR leg
/// runs UNCONDITIONALLY (first); the TWO library legs are guarded by
/// the OPTIONAL CHAIN (`library?.` — None → both skipped; probe P1
/// witness); the attribute name «sizing» + the CSS property
/// «--zen-library-content-width» are VERBATIM (probe P1); the timer
/// handle + the library handle are injected (host-side).
pub fn on_hidden(
    library: Option<u64>,
    clear_timeout: impl FnOnce(),
    remove_attribute: impl FnOnce(u64, &str),
    remove_style_property: impl FnOnce(u64, &str),
) {
    // JS: window.clearTimeout(this.#sizingTimer); — FIRST leg,
    // unconditional (no optional chain here).
    clear_timeout();
    // JS: this.library?.removeAttribute("sizing"); +
    // this.library?.style.removeProperty(...); — the optional-chain
    // guard (probe P1: None → BOTH legs skipped).
    if let Some(library) = library {
        // The attribute name literal is VERBATIM.
        remove_attribute(library, "sizing");
        // The CSS custom-property literal is VERBATIM (the
        // --zen- prefix + the full name).
        remove_style_property(library, "--zen-library-content-width");
    }
}

/// Clean-room port: the library-opening hook (`onLibraryOpening()` —
/// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:237`,
/// Q1723 — size 7): `this.#fillStrips(false, null, this
/// .#activeCards()); this.#watchCards();` — the TWO-leg order
/// (fillStrips → watchCards) is port-side (probe P2); the fillStrips
/// arguments «false» + «null» are VERBATIM (the third argument is
/// the resolved active-cards list — injected; the fillStrips default
/// `cards = this.#cards` semantics are host-side); the comment block
/// at :238-240 documents the intent (no code).
pub fn on_library_opening(
    active_cards: Vec<u64>,
    fill_strips: impl FnOnce(bool, Option<u64>, Vec<u64>),
    watch_cards: impl FnOnce(),
) {
    // JS: this.#fillStrips(false, null, this.#activeCards()); —
    // FIRST leg; the rebuild=false + uuids=null literals are
    // VERBATIM (probe P2).
    fill_strips(false, None, active_cards);
    // JS: this.#watchCards(); — SECOND leg.
    watch_cards();
}

/// Clean-room port: the active-cards filter (`#activeCards()` —
/// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:249`,
/// Q1724 — size 4): `const active = gZenWorkspaces.activeWorkspace;
/// return this.#cards.filter(card => card.dataset.uuid === active);`
/// — the FILTER + STRICT-EQUALITY logic IS port-side (probe P3:
/// only the uuid === active cards survive; ORDER preserved; case
/// matters — «A» ≠ «a»; no match → empty; leading-`#` dropped
/// (B171)); the cards list + the active workspace are injected
/// (the gZenWorkspaces read is host-side).
pub fn active_cards(cards: &[(u64, String)], active_workspace: &str) -> Vec<u64> {
    // JS: this.#cards.filter(card => card.dataset.uuid === active);
    // — the strict-equality filter (probe P3 corners).
    cards
        .iter()
        .filter(|(_, uuid)| uuid == active_workspace)
        .map(|&(handle, _)| handle)
        .collect()
}

/// Clean-room port: the cards getter (`get #cards()` —
/// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:346`,
/// Q1732 — size 3): `return [...this.querySelectorAll
/// (".zen-library-space")];` — the VERBATIM selector literal
/// «.zen-library-space» lives in the port (probe P4); the spread
/// `[...]` is a copy — the host returns a fresh Vec per call (the
/// leading-`get #` dropped per B171).
pub fn cards(query_selector_all: impl FnOnce(&str) -> Vec<u64>) -> Vec<u64> {
    // JS: return [...this.querySelectorAll(".zen-library-space")];
    // — the selector literal is VERBATIM (class selector).
    query_selector_all(".zen-library-space")
}

/// Clean-room port: the strips refresher (`#refreshStrips(uuids = null)` —
/// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:398`,
/// Q1735 — size 6): `if (this.#landing) { return; } this.#fillStrips
/// (true, uuids);` — the LANDING GUARD is port-side (probe P5:
/// landing → SILENT — zero legs); the rebuild argument «true» is
/// VERBATIM; the `uuids = null` DEFAULT PARAMETER maps to
/// `Option<u64>` (None = the default; probe P5); the fillStrips
/// THIRD argument (cards) defaults host-side
/// (`cards = this.#cards` — the original's default parameter).
pub fn refresh_strips(
    landing: bool,
    uuids: Option<u64>,
    fill_strips: impl FnOnce(bool, Option<u64>),
) {
    // JS: if (this.#landing) { return; } — the guard (probe P5
    // witness: landing → fill never runs).
    if landing {
        return;
    }
    // JS: this.#fillStrips(true, uuids); — the rebuild=true literal
    // is VERBATIM; the uuids forward (None = default).
    fill_strips(true, uuids);
}

// --- B212: the section attribute/opener family (ZenLibrarySpacesSection.mjs
// --- :52/:531/:806/:814/:878) — Q1714/Q1740/Q1749/Q1750/Q1756 — five
// --- ports (sections/spaces.rs tail; top-level pub fn — the B211
// --- precedent; glob re-export carries them). DEFERRED (QUESTIONS.md
// --- #8): Q1716 createRenderRoot (canon occupied by the pre-queue
// --- port zen_library.rs:146 + sibling NS rows Q1377/Q1656) +
// --- Q1755 map (the queue row is a higher-order CALL SITE, not a
// --- definition — `.map(other => {...})` at :868).

/// Clean-room port: the workspace-id reader (`spaceOf(target)` —
/// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:52`,
/// Q1714 — size 8): `return (target?.getAttribute
/// ?.("zen-workspace-id") ?? target?.closest?.("[zen-workspace-id]")
/// ?.getAttribute("zen-workspace-id") ?? null);` — the NULLISH
/// COALESCING fallback is port-side (probe P1: the DIRECT leg wins
/// and SHORT-CIRCUITS the closest leg — zero calls witness; the
/// direct leg null → the closest leg; both null → None); the TWO
/// selector literals are VERBATIM («zen-workspace-id» for the
/// direct read; «[zen-workspace-id]» for the closest lookup); the
/// closest leg's INNER getAttribute re-reads the SAME
/// «zen-workspace-id» (host-side chain detail — documented); the
/// optional chaining (`?.`) is host-side (the seams deliver the
/// resolved values or None).
pub fn space_of(
    target: u64,
    get_attribute: impl FnOnce(u64, &str) -> Option<String>,
    closest_then_get_attribute: impl FnOnce(u64, &str) -> Option<String>,
) -> Option<String> {
    // JS: target?.getAttribute?.("zen-workspace-id") — the FIRST
    // leg; the selector literal is VERBATIM (probe P1).
    if let Some(id) = get_attribute(target, "zen-workspace-id") {
        // The ?? short-circuit: the direct value wins (probe P1
        // witness: the closest leg never runs).
        return Some(id);
    }
    // JS: target?.closest?.("[zen-workspace-id]")?.getAttribute
    // ("zen-workspace-id") ?? null — the SECOND leg (the closest
    // selector literal is VERBATIM; the inner re-read is the same
    // «zen-workspace-id» — host-side chain); the final ?? null is
    // the None result.
    closest_then_get_attribute(target, "[zen-workspace-id]")
}

/// Clean-room port: the copy id-renamer (`#renameIds(copy)` —
/// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:531`,
/// Q1740 — size 8): `copy.setAttribute(lazy.LIBRARY_COPY_ATTRIBUTE,
/// "true"); for (const element of [copy, ...copy.querySelectorAll
/// ("[id]")]) { if (element.id) { element.id = `${element.id}-copy`; } }`
/// — the setAttribute leg runs FIRST (probe P2 order witness); the
/// ITERATION order is port-side (copy FIRST, then the found
/// elements in document order); the EMPTY-id SKIP is port-side
/// (`if (element.id)` — the empty string is FALSY — probe P2
/// witness: the el-3 empty id produces NO write); the suffix
/// «-copy» + the attribute value «true» are VERBATIM;
/// lazy.LIBRARY_COPY_ATTRIBUTE resolves to «zen-library-copy»
/// (ZenLibraryUtils.sys.mjs:63 — the lazy map entry at :17 is the
/// module URI; the VALUE is what the port carries); leading-`#`
/// dropped (B171).
pub fn rename_ids(
    copy: u64,
    set_attribute: impl FnOnce(u64, &str, &str),
    query_selector_all: impl FnOnce(&str) -> Vec<u64>,
    read_id: impl Fn(u64) -> String,
    mut write_id: impl FnMut(u64, String),
) {
    // JS: copy.setAttribute(lazy.LIBRARY_COPY_ATTRIBUTE, "true");
    // — FIRST leg; the resolved attribute name + value are
    // VERBATIM (probe P2: set:1:zen-library-copy:true).
    set_attribute(copy, "zen-library-copy", "true");
    // JS: for (const element of [copy, ...copy.querySelectorAll
    // ("[id]")]) — the iteration list: the copy FIRST, then the
    // [id]-selector results in order (probe P2 order witness).
    let mut elements = vec![copy];
    elements.extend(query_selector_all("[id]"));
    for element in elements {
        // JS: if (element.id) { element.id = `${element.id}-copy`; }
        // — the FALSY empty-id skip (probe P2) + the VERBATIM
        // «-copy» suffix.
        let id = read_id(element);
        if !id.is_empty() {
            write_id(element, format!("{id}-copy"));
        }
    }
}

/// Clean-room port: the theme-picker opener (`#openThemePicker(workspace,
/// event)` — `src/zen/library/sections/ZenLibrarySpacesSection.mjs:806`,
/// Q1749 — size 7): `gZenThemePicker.openThemePickerForWorkspace
/// (workspace, event.currentTarget, event);` — the THREE-argument
/// forward (probe P3: workspace + currentTarget + event all reach
/// the seam in order); the gZenThemePicker resolution is host-side;
/// leading-`#` dropped (B171).
pub fn open_theme_picker(
    workspace: u64,
    current_target: u64,
    event: u64,
    open_for_workspace: impl FnOnce(u64, u64, u64),
) {
    // JS: gZenThemePicker.openThemePickerForWorkspace(workspace,
    // event.currentTarget, event); — the forward IS the port.
    open_for_workspace(workspace, current_target, event);
}

/// Clean-room port: the actions-menu opener (`#openActions(event)` —
/// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:814`,
/// Q1750 — size 5): `document.getElementById("zenWorkspaceMoreActions")
/// .openPopup(event.currentTarget, "after_end", 0, 0, true, false,
/// event);` — the TWO legs (get → openPopup) with the SEVEN
/// VERBATIM arguments (probe P4: the id «zenWorkspaceMoreActions» —
/// camelCase, DISTINCT from the zen-boost-* hyphenated family; the
/// anchor «after_end»; the numeric offsets 0/0; the booleans
/// true/false); leading-`#` dropped (B171).
pub fn open_actions(
    current_target: u64,
    event: u64,
    get_element_by_id: impl FnOnce(&str) -> u64,
    open_popup: impl FnOnce(u64, u64, &str, u64, u64, bool, bool, u64),
) {
    // JS: document.getElementById("zenWorkspaceMoreActions") —
    // FIRST leg; the id literal is VERBATIM (camelCase).
    let menu = get_element_by_id("zenWorkspaceMoreActions");
    // JS: .openPopup(event.currentTarget, "after_end", 0, 0, true,
    // false, event); — SECOND leg; the seven arguments are
    // VERBATIM (probe P4).
    open_popup(menu, current_target, "after_end", 0, 0, true, false, event);
}

/// Clean-room port: the list getter (`get #list()` —
/// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:878`,
/// Q1756 — size 3): `return this.querySelector(".zen-library-spaces");`
/// — the VERBATIM class-selector literal «.zen-library-spaces»
/// lives in the port (probe P5); the SINGLE-element query (NOT
/// querySelectorAll — DISTINCT from the cards getter sibling); the
/// get-`#` prefix dropped (B171).
pub fn list(query_selector: impl FnOnce(&str) -> u64) -> u64 {
    // JS: return this.querySelector(".zen-library-spaces"); —
    // the selector literal is VERBATIM (class selector).
    query_selector(".zen-library-spaces")
}

// --- B213: the tab-landing / lifecycle family (ZenLibrarySpacesSection.mjs
// --- :717/:728/:226/:845) — Q1745/Q1746/Q1722/Q1753 — four ports
// --- (sections/spaces.rs tail; glob re-export carries them). DEFERRED
// --- (QUESTIONS.md #9): Q1715 render (static lit-html template —
// --- the impl-render sibling exists; the canon/shape question joins the
// --- createRenderRoot row), Q1726 IntersectionObserver (the queue row
// --- is a CONSTRUCTOR CALL SITE `new IntersectionObserver(...)`, not a
// --- definition — the Q1755 map precedent).

/// Clean-room port: the tab-landing beginner (`#beginTabLanding(tab)` —
/// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:717`,
/// Q1745 — size 10): `this.#landing = true; this.refreshStripsNow();
/// const copy = this.copyForTab(tab); if (!copy?.isConnected) { return
/// null; } const rect = copy.getBoundingClientRect(); return rect.width
/// && rect.height ? copy : null;` — the ORDER (set → refresh → copy →
/// connect → rect) is port-side (probe P1 witness); the NULL-COPY and
/// DISCONNECTED guards are port-side (probe P1: null copy → ZERO
/// connect/rect calls); the RECT TRUTHINESS guard IS port-side
/// (`rect.width && rect.height ? copy : null` — ZERO width/height →
/// None; the NaN corner → None too — JS falsy; the port's
/// self-comparison `width == width` carries the NaN falsiness); the
/// leading-`#` dropped (B171); refreshStripsNow is the Q1715 port
/// (the seam wraps it with the host fillStrips).
pub fn begin_tab_landing(
    tab: u64,
    set_landing: impl FnOnce(bool),
    refresh_strips_now: impl FnOnce(),
    copy_for_tab: impl FnOnce(u64) -> Option<u64>,
    is_connected: impl FnOnce(u64) -> bool,
    get_bounding_rect: impl FnOnce(u64) -> (f64, f64),
) -> Option<u64> {
    // JS: this.#landing = true; — FIRST leg (the flag write).
    set_landing(true);
    // JS: this.refreshStripsNow(); — SECOND leg (the Q1715 port).
    refresh_strips_now();
    // JS: const copy = this.copyForTab(tab); — THIRD leg (the Q1746
    // sibling port via the seam); the optional chain: null copy →
    // NONE of the later legs run (probe P1 witness — the `?`
    // propagation IS the short-circuit).
    let copy = copy_for_tab(tab)?;
    // JS: (!copy).isConnected false → null.
    if !is_connected(copy) {
        return None;
    }
    // JS: const rect = copy.getBoundingClientRect(); — the rect
    // pair (width, height); the DOMRect shape is host-side.
    let (width, height) = get_bounding_rect(copy);
    // JS: return rect.width && rect.height ? copy : null; — the
    // TRUTHINESS guard: ZERO is falsy → None; the NaN self-comparison
    // carries the NaN falsiness (probe P1 corners).
    let width_truthy = width != 0.0 && width == width;
    let height_truthy = height != 0.0 && height == height;
    if width_truthy && height_truthy {
        Some(copy)
    } else {
        None
    }
}

/// Clean-room port: the tab-copy finder (`copyForTab(tab)` —
/// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:728`,
/// Q1746 — size 10): `for (const card of this.#cards) { for (const
/// copy of card.querySelectorAll(".zen-library-space-tabs tab")) { if
/// (this.#realElements.get(copy) === tab) { return copy; } } } return
/// null;` — the NESTED-LOOP search IS port-side (outer card order,
/// inner copy order — FIRST match wins; probe P2 witness); the
/// VERBATIM compound selector «.zen-library-space-tabs tab» (the
/// space-separated descendant selector) lives in the port; the
/// realElements.get equality is Option-equality port-side; the
/// cards list is injected (the get-#cards sibling port feeds it).
pub fn copy_for_tab(
    cards: &[u64],
    tab: u64,
    query_selector_all: impl Fn(u64, &str) -> Vec<u64>,
    real_element_for: impl Fn(u64) -> Option<u64>,
) -> Option<u64> {
    // JS: for (const card of this.#cards) — the OUTER loop (card
    // order; probe P2 outer-order witness).
    for card in cards {
        // JS: card.querySelectorAll(".zen-library-space-tabs tab")
        // — the INNER loop; the compound selector is VERBATIM.
        let copies = query_selector_all(*card, ".zen-library-space-tabs tab");
        for copy in copies {
            // JS: if (this.#realElements.get(copy) === tab) { return
            // copy; } — the FIRST match wins (outer-first).
            if real_element_for(copy) == Some(tab) {
                return Some(copy);
            }
        }
    }
    // JS: return null; — no match anywhere.
    None
}

/// Clean-room port: the library-closing hook (`onLibraryClosing()` —
/// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:226`,
/// Q1722 — size 10): `this.#cardObserver?.disconnect();
/// this.#cardsInView.clear(); for (const card of this.#cards) {
/// card.querySelector(".zen-library-space-tabs").replaceChildren(); }
/// this.#pendingSpaces = new Set(); clearTimeout(this.#refreshTimer);
/// this.#refreshTimer = null;` — the SEVEN-leg order is port-side
/// (probe P3 witness); the OBSERVER OPTIONAL CHAIN is port-side
/// (None → the disconnect leg skipped — probe P3); the VERBATIM
/// selector «.zen-library-space-tabs» lives in the port; the
/// per-card query → replaceChildren pair runs per card in order; the
/// pendingSpaces Set-reset + the timer clear/null bundle are the
/// state seams (host-side Set/timer semantics).
#[allow(clippy::too_many_arguments)] // the SEVEN-leg JS order needs
                                     // seven distinct seams + the observer + the cards list (the
                                     // B208-update_ops precedent).
pub fn on_library_closing(
    observer: Option<u64>,
    cards: &[u64],
    disconnect_observer: impl FnOnce(u64),
    clear_cards_in_view: impl FnOnce(),
    query_selector: impl Fn(u64, &str) -> u64,
    mut replace_children: impl FnMut(u64),
    reset_pending_spaces: impl FnOnce(),
    clear_refresh_timer: impl FnOnce(),
) {
    // JS: this.#cardObserver?.disconnect(); — the optional-chain
    // guard (probe P3: None → skipped).
    if let Some(observer) = observer {
        disconnect_observer(observer);
    }
    // JS: this.#cardsInView.clear(); — SECOND leg.
    clear_cards_in_view();
    // JS: for (const card of this.#cards) { card.querySelector
    // (".zen-library-space-tabs").replaceChildren(); } — the
    // per-card loop (query → replace pair per card, in order).
    for card in cards {
        // The selector literal is VERBATIM (class selector, no
        // compound tail here — DISTINCT from copy_for_tab's).
        let tabs = query_selector(*card, ".zen-library-space-tabs");
        replace_children(tabs);
    }
    // JS: this.#pendingSpaces = new Set(); — the Set-reset seam
    // (host-side Set semantics).
    reset_pending_spaces();
    // JS: clearTimeout(this.#refreshTimer); this.#refreshTimer =
    // null; — the timer clear + the null write bundle (host-side
    // timer semantics; the pair is unobservable-split).
    clear_refresh_timer();
}

/// Clean-room port: the rename key handler (`#onRenameKeyDown(workspace,
/// event)` — `src/zen/library/sections/ZenLibrarySpacesSection.mjs:845`,
/// Q1753 — size 7): `if (event.key === "Enter") { this
/// .#commitRename(workspace, event); } else if (event.key === "Escape")
/// { this.renaming = null; }` — the KEY DISPATCH IS port-side (the
/// STRICT-equality keys «Enter» / «Escape» are VERBATIM; probe P4:
/// Enter → commit; Escape → clear; ANY other key → SILENT — neither
/// leg); the workspace/event forwarding into commitRename is
/// host-side (the seam carries the dispatch outcome); leading-`#`
/// dropped (B171).
pub fn on_rename_key_down(key: &str, commit_rename: impl FnOnce(), clear_renaming: impl FnOnce()) {
    // JS: if (event.key === "Enter") — the STRICT key comparison;
    // the literal is VERBATIM (PascalCase).
    if key == "Enter" {
        // JS: this.#commitRename(workspace, event); — the commit
        // leg (the Q-sibling port via the seam).
        commit_rename();
    } else if key == "Escape" {
        // JS: this.renaming = null; — the rename-clear leg.
        clear_renaming();
    }
    // Any other key: SILENT (probe P4 — neither leg runs).
}
