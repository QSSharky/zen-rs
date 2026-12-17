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

// --- B214: the rename/drag/metrics family (ZenLibrarySpacesSection.mjs
// --- :833/:882/:1085/:334/:356) — Q1752/Q1757/Q1766/Q1731/Q1733 —
// --- five ports (sections/spaces.rs tail; glob re-export carries
// --- them). EXCLUDED before clustering: Q1751 changeIcon (the
// --- nested ASYNC onSelect lambda inside the options object —
// --- the seam shape needs a separate next-iteration attempt).

/// Clean-room port: the rename committer (`#commitRename(workspace,
/// event)` — `src/zen/library/sections/ZenLibrarySpacesSection.mjs:833`,
/// Q1752 — size 11): `if (this.renaming !== workspace.uuid) { return;
/// } const newName = event.target.value.trim(); this.renaming = null;
/// if (newName && newName !== workspace.name) { workspace.name =
/// newName; gZenWorkspaces.saveWorkspace(workspace); }` — the
/// GUARD-FIRST order is port-side (probe P1 witness: the uuid
/// mismatch → NOTHING else runs); the TRIM is PORT-side (B209
/// precedent; the JS-trim-vs-Rust-trim Unicode-edge quirk is
/// documented in FINDINGS); the renaming-clear is UNCONDITIONAL
/// (probe P1 witness: the clear runs BEFORE the guard — even for
/// the empty/equal newName); the TRUTHINESS short-circuit is
/// port-side (empty-after-trim → the name is NOT read — probe P1
/// witness); the strict inequality + the write → save order are
/// port-side; the leading-`#` dropped (B171).
#[allow(clippy::too_many_arguments)] // the EIGHT-seam JS order needs
                                     // eight distinct seams + the workspace + the renaming state (the
                                     // B213 on_library_closing / update_ops.rs precedent).
pub fn commit_rename(
    workspace: u64,
    renaming: Option<u64>,
    read_uuid: impl FnOnce(u64) -> Option<u64>,
    read_input_value: impl FnOnce() -> String,
    clear_renaming: impl FnOnce(),
    read_name: impl FnOnce(u64) -> String,
    write_name: impl FnOnce(u64, String),
    save_workspace: impl FnOnce(u64),
) {
    // JS: if (this.renaming !== workspace.uuid) { return; } —
    // the GUARD-FIRST leg (probe P1 witness); the Option
    // equality carries the strict !== (None-vs-Some = mismatch).
    if renaming != read_uuid(workspace) {
        return;
    }
    // JS: const newName = event.target.value.trim(); — the
    // read + TRIM leg (the trim is PORT-side; the B209
    // precedent).
    let new_name = read_input_value().trim().to_string();
    // JS: this.renaming = null; — the UNCONDITIONAL clear (the
    // clear precedes the guard — probe P1 witness).
    clear_renaming();
    // JS: if (newName && newName !== workspace.name) — the
    // TRUTHINESS short-circuit (empty-after-trim → the name is
    // NOT read — probe P1 witness) + the strict inequality.
    if !new_name.is_empty() && read_name(workspace) != new_name {
        // JS: workspace.name = newName; gZenWorkspaces
        // .saveWorkspace(workspace); — the write → save order.
        write_name(workspace, new_name);
        save_workspace(workspace);
    }
}

/// Clean-room port: the pointer-move drag tracker (`#onPointerMove
/// (event)` — `src/zen/library/sections/ZenLibrarySpacesSection.mjs:882`,
/// Q1757 — size 7): `if (this.#dragIndex === -1) { return; }
/// this.#lastPointerX = event.clientX; this.#updateDrag();` — the
/// STRICT -1 SENTINEL guard is port-side (probe P2 witness: ONLY
/// -1 is silent; -2/0/3 all run); the clientX write + the
/// updateDrag delegation order is port-side; the dragIndex/clientX
/// state is injected (the host state seams); updateDrag is the
/// Q1758 sibling via the seam; leading-`#` dropped (B171).
pub fn on_pointer_move(
    client_x: f64,
    drag_index: i64,
    write_last_pointer_x: impl FnOnce(f64),
    update_drag: impl FnOnce(),
) {
    // JS: if (this.#dragIndex === -1) { return; } — the STRICT
    // sentinel comparison (probe P2: -1 silent, everything else
    // runs).
    if drag_index == -1 {
        return;
    }
    // JS: this.#lastPointerX = event.clientX; — the write leg
    // (the float clientX forwards verbatim).
    write_last_pointer_x(client_x);
    // JS: this.#updateDrag(); — the delegation leg (the Q1758
    // sibling port via the seam).
    update_drag();
}

/// Clean-room port: the plus-button width measurer (`#plusButtonWidth
/// ()` — `src/zen/library/sections/ZenLibrarySpacesSection.mjs:1085`,
/// Q1766 — size 10): `const list = this.querySelector
/// (".zen-library-spaces"); const button = this.querySelector
/// (".zen-swipe-add-space-container"); if (!list || !button) {
/// return PLUS_BUTTON_WIDTH_PX; } const { width } = window
/// .windowUtils.getBoundsWithoutFlushing(button); const gap =
/// parseFloat(window.getComputedStyle(list).columnGap) || 0; return
/// (width || PLUS_BUTTON_WIDTH_PX) + gap;` — BOTH queries run
/// BEFORE the null guard (probe P3 witness: the list-null case
/// still queries the button); the TWO selector literals are
/// VERBATIM («.zen-library-spaces» — the SAME literal as the B212
/// list port; «.zen-swipe-add-space-container»); the module
/// constant PLUS_BUTTON_WIDTH_PX = 50 (:22) lives in the port;
/// the TWO TRUTHINESS fallbacks are port-side (`|| 0` for the gap:
/// NaN/±0 → 0.0; `|| PLUS_BUTTON_WIDTH_PX` for the width: 0/NaN/
/// -0 → the constant — probe P3 corners); the parseFloat legs
/// are host-side (the seams deliver parsed f64); get-`#` dropped
/// (B171).
pub fn plus_button_width(
    query_selector: impl Fn(&str) -> Option<u64>,
    get_bounds_width: impl FnOnce(u64) -> f64,
    get_column_gap: impl FnOnce(u64) -> f64,
) -> f64 {
    // JS: const PLUS_BUTTON_WIDTH_PX = 50; (:22 — the module
    // constant; the port carries the VERBATIM value).
    const PLUS_BUTTON_WIDTH_PX: f64 = 50.0;
    // JS: const list = this.querySelector(".zen-library-spaces")
    // ; — the FIRST query (the selector is VERBATIM).
    let list = query_selector(".zen-library-spaces");
    // JS: const button = this.querySelector
    // (".zen-swipe-add-space-container"); — the SECOND query
    // (BOTH queries run BEFORE the guard — probe P3 witness).
    let button = query_selector(".zen-swipe-add-space-container");
    // JS: if (!list || !button) { return PLUS_BUTTON_WIDTH_PX; }
    // — the null guard → the constant.
    let (Some(list), Some(button)) = (list, button) else {
        return PLUS_BUTTON_WIDTH_PX;
    };
    // JS: const { width } = window.windowUtils
    // .getBoundsWithoutFlushing(button); — the bounds leg.
    let width = get_bounds_width(button);
    // JS: parseFloat(window.getComputedStyle(list).columnGap)
    // — the gap read (the parseFloat is host-side).
    let gap_raw = get_column_gap(list);
    // JS: ... || 0 — the TRUTHINESS gap fallback (NaN/±0 → 0.0
    // — probe P3 corners).
    let gap = if gap_raw.is_nan() || gap_raw == 0.0 {
        0.0
    } else {
        gap_raw
    };
    // JS: return (width || PLUS_BUTTON_WIDTH_PX) + gap; — the
    // TRUTHINESS width fallback (0/NaN/-0 → the constant —
    // probe P3 corners) + the gap sum.
    let width_or_fallback = if width.is_nan() || width == 0.0 {
        PLUS_BUTTON_WIDTH_PX
    } else {
        width
    };
    width_or_fallback + gap
}

/// Clean-room port: the cards-width measurer (`#cardsWidth(list)` —
/// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:334`,
/// Q1731 — size 11): `const cards = this.#cards; const {
/// paddingLeft, paddingRight } = window.getComputedStyle(list);
/// const padding = parseFloat(paddingLeft) + parseFloat
/// (paddingRight); if (!cards.length) { return padding; } const
/// first = cards[0]; const last = cards.at(-1); return last
/// .offsetLeft + last.offsetWidth - first.offsetLeft + padding;`
/// — the PADDING leg runs BEFORE the empty guard (probe P4
/// witness); the empty-cards guard returns the padding ALONE;
/// `.at(-1)` is the len-1 LAST element; the left-to-right sum
/// order is port-side (probe P4 order witness: left(last) →
/// width(last) → left(first) → padding); the parseFloat legs are
/// host-side (the seams deliver the parsed pair; the NaN
/// propagation is inherent to the f64 sum); the cards list is
/// injected; get-`#` dropped (B171).
pub fn cards_width(
    list: u64,
    cards: &[u64],
    get_padding: impl FnOnce(u64) -> (f64, f64),
    offset_left: impl Fn(u64) -> f64,
    offset_width: impl Fn(u64) -> f64,
) -> f64 {
    // JS: const { paddingLeft, paddingRight } = window
    // .getComputedStyle(list); — the padding leg (BEFORE the
    // guard — probe P4 witness).
    let (padding_left, padding_right) = get_padding(list);
    // JS: const padding = parseFloat(paddingLeft) + parseFloat
    // (paddingRight); — the sum (the parseFloat is host-side;
    // the NaN propagation is inherent).
    let padding = padding_left + padding_right;
    // JS: if (!cards.length) { return padding; } — the empty
    // guard → the padding ALONE.
    if cards.is_empty() {
        return padding;
    }
    // JS: const first = cards[0]; const last = cards.at(-1);
    // — the FIRST + the LAST (.at(-1) = len-1; the guard above
    // guarantees non-emptiness).
    let first = cards[0];
    let last = cards[cards.len() - 1];
    // JS: return last.offsetLeft + last.offsetWidth -
    // first.offsetLeft + padding; — the left-to-right sum
    // (probe P4 order witness).
    offset_left(last) + offset_width(last) - offset_left(first) + padding
}

/// Clean-room port: the scroll-borders updater (`#updateScrollBorders
/// (body)` — `src/zen/library/sections/ZenLibrarySpacesSection.mjs:356`,
/// Q1733 — size 11): `if (!body) { return; } const max = body
/// .scrollHeight - body.clientHeight; body.toggleAttribute
/// ("scrolled-top", body.scrollTop > 1); body.toggleAttribute
/// ("scrolled-bottom", max > 1 && body.scrollTop < max - 1);` —
/// the FALSY-body guard is port-side (None → SILENT — probe P5
/// witness: the metrics are NOT read); the TWO attribute names +
/// the threshold 1 are VERBATIM («scrolled-top» / «scrolled-
/// bottom»); the TOP toggle runs FIRST (probe P5 order witness);
/// the compound bottom condition (max > 1 && scrollTop < max - 1)
/// is port-side; the metrics triple (scrollHeight, clientHeight,
/// scrollTop) arrives via one read seam; the leading-`#` dropped
/// (B171).
pub fn update_scroll_borders(
    body: Option<u64>,
    read_metrics: impl FnOnce(u64) -> (f64, f64, f64),
    mut toggle_attribute: impl FnMut(u64, &str, bool),
) {
    // JS: if (!body) { return; } — the FALSY-body guard (None →
    // silent — probe P5 witness).
    let Some(body) = body else {
        return;
    };
    // JS: const max = body.scrollHeight - body.clientHeight;
    // — the metrics triple via one read seam + the max sum.
    let (scroll_height, client_height, scroll_top) = read_metrics(body);
    let max = scroll_height - client_height;
    // JS: body.toggleAttribute("scrolled-top", body.scrollTop
    // > 1); — the TOP toggle FIRST (probe P5 order witness);
    // the name + threshold are VERBATIM.
    toggle_attribute(body, "scrolled-top", scroll_top > 1.0);
    // JS: body.toggleAttribute("scrolled-bottom", max > 1 &&
    // body.scrollTop < max - 1); — the BOTTOM toggle; the
    // compound condition is port-side; the name + threshold
    // are VERBATIM.
    toggle_attribute(body, "scrolled-bottom", max > 1.0 && scroll_top < max - 1.0);
}

// --- B215: the lifecycle/drag family (ZenLibrarySpacesSection.mjs
// --- :162/:179/:201/:890) — Q1717/Q1718/Q1719/Q1758 — four ports,
// --- ONE iteration. TWO of them (connected_callback /
// --- disconnected_callback — Q1717/Q1718) live in spaces_lifecycle.rs
// --- (the collision with the zen::spaces same-name exports forces
// --- the own-module placement + the withheld re-export — the
// --- B167/B179 precedent; the sections/mod.rs note). The TWO below
// --- keep unique names (the glob re-export carries them — the
// --- B211-B214 pattern). Cluster-scoping note: the sizes 16/21/14/
// --- 12 exceed the easy proxy threshold — the bodies are FLAT
// --- linear sequences (listener registration/removal + linear
// --- arithmetic); ONE lifecycle/drag family iteration.

/// Clean-room port: the lifecycle-updater (`updated(changedProperties)`
/// — `src/zen/library/sections/ZenLibrarySpacesSection.mjs:201`,
/// Q1719 — size 14): `super.updated(changedProperties);` +
/// `this.#fillStrips(false, null, this.#activeCards());` (the
/// rebuild=false + uuids=null VERBATIM literals; the activeCards()
/// call happens INSIDE the port) + `this.#watchCards();` +
/// `this.#updateLibraryWidth();` + the per-card loop (the
/// «.zen-library-space-body» selector VERBATIM → the Q1733
/// sibling via the Option seam) + the conditional renaming branch
/// (the has("renaming") check FIRST + the renaming truthiness
/// models the Option-ness — the uuid non-empty assumption — the
/// «.zen-library-space-name-input» selector VERBATIM → the
/// optional input chain: focus THEN select; None → NEITHER —
/// probe P3 witness); the super call is the host-chained base
/// leg; the sibling ports arrive via the seams (Q1735/Q1725/
/// Q1727/Q1733 family).
#[allow(clippy::too_many_arguments)]
pub fn updated(
    super_updated: impl FnOnce(),
    active_cards: impl FnOnce() -> Vec<u64>,
    fill_strips: impl FnOnce(bool, Option<u64>, Vec<u64>),
    watch_cards: impl FnOnce(),
    update_library_width: impl FnOnce(),
    cards: &[u64],
    query_body: impl Fn(u64, &str) -> Option<u64>,
    update_scroll_borders: impl Fn(Option<u64>),
    renaming_changed: bool,
    renaming: Option<u64>,
    query_input: impl FnOnce(&str) -> Option<u64>,
    focus_input: impl FnOnce(u64),
    select_input: impl FnOnce(u64),
) {
    // JS: super.updated(changedProperties); — the base-class leg.
    super_updated();
    // JS: this.#fillStrips(false, null, this.#activeCards());
    // — the rebuild=false + uuids=null VERBATIM literals; the
    // activeCards() call happens INSIDE the port (the seam).
    fill_strips(false, None, active_cards());
    // JS: this.#watchCards(); — the second leg (the Q1725
    // sibling via the seam).
    watch_cards();
    // JS: this.#updateLibraryWidth(); — the third leg (the
    // Q1727 sibling via the seam).
    update_library_width();
    // JS: for (const card of this.#cards) { this
    // .#updateScrollBorders(card.querySelector
    // (".zen-library-space-body")); } — the per-card loop; the
    // selector literal is VERBATIM; the Q1733 sibling via the
    // seam (the Option body — the null corner).
    for card in cards {
        update_scroll_borders(query_body(*card, ".zen-library-space-body"));
    }
    // JS: if (changedProperties.has("renaming") && this
    // .renaming) — the TWO-part guard (the has() check FIRST);
    // the renaming truthiness models the Option-ness (the uuid
    // is non-empty when Some — documented assumption).
    if renaming_changed && renaming.is_some() {
        // JS: const input = this.querySelector
        // (".zen-library-space-name-input"); — the selector
        // literal is VERBATIM (port-side, through the seam).
        let input = query_input(".zen-library-space-name-input");
        // JS: input?.focus(); input?.select(); — the optional
        // chain: None → NEITHER leg (probe P3 witness); Some
        // → focus THEN select (order).
        if let Some(input) = input {
            focus_input(input);
            select_input(input);
        }
    }
}

/// Clean-room port: the drag updater (`#updateDrag()` —
/// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:890`,
/// Q1758 — size 12): `const scrolled = this.#list.scrollLeft -
/// this.#dragStartScroll; const travel = this.#lastPointerX -
/// this.#dragStartX + scrolled; cards[this.#dragIndex].style
/// .translate = `${travel}px 0`; const centerX = this
/// .#dragCenterX + travel; const index = this.#slotCenters
/// .filter(center => centerX > center).length; if (index !==
/// this.#dropIndex) { this.#dropIndex = index; this.#shiftCards
/// (cards); }` — the scroll/travel arithmetic is PORT-side
/// (left-to-right sum order); the translate template suffix
/// «px 0» is VERBATIM (the JS numeric toString vs Rust Display
/// formatting corner — FINDINGS); the card read uses get()
/// (the host invariant keeps drag_index in range — the invalid
/// index skips the leg defensively); the filter count is
/// PORT-side with the STRICT > compare (equality does NOT count
/// — probe P4 witness); the guard + the drop-index write + the
/// shift order is port-side (equal index → NEITHER leg); the
/// leading-`#` dropped (B171).
#[allow(clippy::too_many_arguments)]
pub fn update_drag(
    cards: &[u64],
    scroll_left: f64,
    drag_start_scroll: f64,
    last_pointer_x: f64,
    drag_start_x: f64,
    drag_index: usize,
    drag_center_x: f64,
    slot_centers: &[f64],
    drop_index: usize,
    set_style_translate: impl FnOnce(u64, String),
    set_drop_index: impl FnOnce(usize),
    shift_cards: impl FnOnce(&[u64]),
) {
    // JS: const scrolled = this.#list.scrollLeft -
    // this.#dragStartScroll; — the scroll delta (state injected).
    let scrolled = scroll_left - drag_start_scroll;
    // JS: const travel = this.#lastPointerX - this.#dragStartX +
    // scrolled; — the travel sum (left-to-right order).
    let travel = last_pointer_x - drag_start_x + scrolled;
    // JS: cards[this.#dragIndex].style.translate = `${travel}px
    // 0`; — the card read + the VERBATIM template suffix «px
    // 0» (the host invariant keeps drag_index in range — the
    // port reads via get(), the invalid index skips the leg
    // defensively; the JS numeric toString vs Rust Display
    // formatting corner — FINDINGS).
    if let Some(card) = cards.get(drag_index) {
        set_style_translate(*card, format!("{travel}px 0"));
    }
    // JS: const centerX = this.#dragCenterX + travel;
    let center_x = drag_center_x + travel;
    // JS: const index = this.#slotCenters.filter(center =>
    // centerX > center).length; — the STRICT > count (port-side
    // filter; equality does NOT count — probe P4 witness).
    let index = slot_centers
        .iter()
        .filter(|&&center| center_x > center)
        .count();
    // JS: if (index !== this.#dropIndex) { this.#dropIndex =
    // index; this.#shiftCards(cards); } — the guard + the
    // drop-index write + the shift order (probe P4 silent
    // corner: equal index → NEITHER leg).
    if index != drop_index {
        set_drop_index(index);
        shift_cards(cards);
    }
}

// --- B216: the drag-pointer family (ZenLibrarySpacesSection.mjs
// --- :853/:903/:925/:941) — Q1754/Q1759/Q1760/Q1762 — 4 ports
// --- (tail of sections/spaces.rs; glob re-export carries them —
// --- B211-B214 pattern; unique names, zero collisions repo-wide).
// --- Sizes 24/21/15/27 exceed the easy proxy — flat-family default
// --- (the bodies are LINEAR pointer-state sequences; the ONE
// --- conditional spine is the -1 sentinel guards; probe
// --- b216_probe.js PROBE_OK). Q1762 onPointerUp is ASYNC in JS —
// --- the TWO await points (updateComplete + the rAF promise) are
// --- linearized as seams (a `pub async fn` with no await in the
// --- body would trip clippy::unused_async; the host wires the
// --- real waits).

/// Clean-room port: the pointer-down drag starter (`#onPointerDown
/// (event)` — `src/zen/library/sections/ZenLibrarySpacesSection.mjs:853`,
/// Q1754 — size 24): button guard + closest(".zen-library-space") +
/// indexOf + FIVE state writes + the list scrollLeft read + the
/// card bounds + the slot-centers filter/map + the «dragging» attr +
/// pointer capture + preventDefault + the autoScroll delegation —
/// 16 legs on the full path (probe P1 witness). The leading-`#`
/// dropped (B171). The callsite is the template binding :1049
/// (@pointerdown — NOT a lambda wrapper; the definition head).
#[allow(clippy::too_many_arguments)]
pub fn on_pointer_down(
    button: i64,
    client_x: f64,
    pointer_id: u64,
    cards: &[u64],
    closest_card: impl FnOnce(&str) -> Option<u64>,
    read_scroll_left: impl FnOnce() -> f64,
    mut bounds_of: impl FnMut(u64) -> (f64, f64),
    write_drag_index: impl FnOnce(i64),
    write_drop_index: impl FnOnce(i64),
    write_drag_start_x: impl FnOnce(f64),
    write_last_pointer_x: impl FnOnce(f64),
    write_drag_start_scroll: impl FnOnce(f64),
    write_drag_center_x: impl FnOnce(f64),
    write_slot_centers: impl FnOnce(Vec<f64>),
    set_card_attr: impl FnOnce(u64, &str, &str),
    set_pointer_capture: impl FnOnce(u64),
    prevent_default: impl FnOnce(),
    auto_scroll: impl FnOnce(),
) {
    // JS: if (event.button !== 0) { return; } — the STRICT
    // left-button guard (probe P1: buttons 1 and 2 both silent).
    if button != 0 {
        return;
    }
    // JS: const card = event.currentTarget.closest
    // (".zen-library-space"); — the VERBATIM class-selector
    // literal lives in the port (probe P1 closest-first witness).
    let card = closest_card(".zen-library-space");
    // JS: this.#dragIndex = cards.indexOf(card); this.#dropIndex =
    // this.#dragIndex; — the indexOf (a NOT-IN-CARDS element gives
    // -1; null gives -1; probe P1 miss witness: the FULL path runs
    // at -1 — the element EXISTS so JS computes its bounds fine).
    let drag_index = match card {
        Some(c) => cards.iter().position(|&x| x == c).map_or(-1, |i| i as i64),
        None => -1,
    };
    write_drag_index(drag_index);
    write_drop_index(drag_index);
    // JS: this.#dragStartX = event.clientX; this.#lastPointerX =
    // event.clientX; — the two VERBATIM float writes (the SAME
    // value forwards twice).
    write_drag_start_x(client_x);
    write_last_pointer_x(client_x);
    // JS: this.#dragStartScroll = this.#list.scrollLeft; — the
    // getter + read folded into ONE seam (the list-getter sibling
    // `list()` at :300 shapes the selector).
    let scroll_left = read_scroll_left();
    write_drag_start_scroll(scroll_left);
    // JS: const cardRect = window.windowUtils
    // .getBoundsWithoutFlushing(card); — the null-card STOP: JS
    // THROWS at getBoundsWithoutFlushing(null); the port returns
    // after the 7-leg prefix (no panic — B193; probe P1 null
    // witness).
    let card_handle = match card {
        Some(c) => c,
        None => return,
    };
    // JS: this.#dragCenterX = cardRect.left + cardRect.width / 2;
    // — the bounds seam returns (left, width) HERE (the autoScroll
    // sibling reads (left, right) — per-use rect shapes).
    let (left, width) = bounds_of(card_handle);
    write_drag_center_x(left + width / 2.0);
    // JS: this.#slotCenters = cards.filter((other, i) => i !==
    // this.#dragIndex).map(other => { const rect = ...; return
    // rect.left + rect.width / 2; }); — the port-side filter (the
    // -1 sentinel passes ALL cards — probe P1 miss-slots-all) +
    // the per-card bounds leg in order.
    let mut centers: Vec<f64> = Vec::new();
    for (i, other) in cards.iter().enumerate() {
        if i as i64 == drag_index {
            continue;
        }
        let (l, w) = bounds_of(*other);
        centers.push(l + w / 2.0);
    }
    write_slot_centers(centers);
    // JS: card.setAttribute("dragging", "true"); — BOTH literals
    // VERBATIM (probe P1 attr witness).
    set_card_attr(card_handle, "dragging", "true");
    // JS: event.currentTarget.setPointerCapture(event.pointerId);
    set_pointer_capture(pointer_id);
    // JS: event.preventDefault();
    prevent_default();
    // JS: this.#autoScroll(); — the Q1759 sibling via the seam.
    auto_scroll();
}

/// Clean-room port: the drag auto-scroller (`#autoScroll()` —
/// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:903`,
/// Q1759 — size 21): the STRICT -1 sentinel guard + the list
/// getter + the bounds + the edge-step arithmetic (48/12 local
/// consts — the B214 PLUS_BUTTON_WIDTH_PX precedent) + the
/// scroll write with the RE-READ clamp capture + the updateDrag
/// delegation + the UNCONDITIONAL rAF schedule tail — 7 legs on
/// the stepped path, 3 on the no-step path (probe P2 witnesses).
/// The recursion `() => this.#autoScroll()` is host-wired.
#[allow(clippy::too_many_arguments)]
pub fn auto_scroll(
    drag_index: i64,
    last_pointer_x: f64,
    query_list: impl FnOnce(&str) -> u64,
    bounds_of: impl FnOnce(u64) -> (f64, f64),
    mut read_scroll_left: impl FnMut() -> f64,
    write_scroll_left: impl FnOnce(f64),
    update_drag: impl FnOnce(),
    schedule_frame: impl FnOnce(),
) {
    // JS: if (this.#dragIndex === -1) { return; } — the STRICT
    // sentinel (probe P2: -1 silent; -2 RUNS).
    if drag_index == -1 {
        return;
    }
    // JS: const SCROLL_EDGE_PX = 48; const SCROLL_STEP_PX = 12;
    // (:23/:24 — module consts; the B214 local-const precedent).
    const SCROLL_EDGE_PX: f64 = 48.0;
    const SCROLL_STEP_PX: f64 = 12.0;
    // JS: const list = this.#list; const rect = window.windowUtils
    // .getBoundsWithoutFlushing(list); — the getter (the
    // «.zen-library-spaces» literal via the seam — the list()
    // sibling :300 shape) + the bounds (left, right HERE).
    let list = query_list(".zen-library-spaces");
    let (left, right) = bounds_of(list);
    // JS: let step = 0; if (this.#lastPointerX < rect.left +
    // SCROLL_EDGE_PX) { step = -SCROLL_STEP_PX; } else if
    // (this.#lastPointerX > rect.right - SCROLL_EDGE_PX) { step =
    // SCROLL_STEP_PX; } — the edge arithmetic (probe P2: the
    // equality corner — exactly left+48 → NO step; the right
    // compare is rect.right - 48, NOT a 4x-step bound).
    let mut step = 0.0;
    if last_pointer_x < left + SCROLL_EDGE_PX {
        step = -SCROLL_STEP_PX;
    } else if last_pointer_x > right - SCROLL_EDGE_PX {
        step = SCROLL_STEP_PX;
    }
    // JS: if (step) { — the truthy guard (±12 vs 0 — the port
    // compares != 0.0; the values are exact integers).
    if step != 0.0 {
        // JS: const before = list.scrollLeft; list.scrollLeft +=
        // step; — the read + the write (the host clamps the write;
        // probe P2 clamp corners).
        let before = read_scroll_left();
        write_scroll_left(before + step);
        // JS: if (list.scrollLeft !== before) { this.#updateDrag();
        // } — the RE-READ (the clamp capture: the partial clamp
        // runs updateDrag; the full clamp does NOT — probe P2).
        let after = read_scroll_left();
        if after != before {
            update_drag();
        }
    }
    // JS: this.#scrollFrame = requestAnimationFrame(() => this
    // .#autoScroll()); — the UNCONDITIONAL tail (the recursion +
    // the handle store are host-wired; the port leg is the single
    // schedule call — probe P2 tail witness).
    schedule_frame();
}

/// Clean-room port: the shift-attr applier (`#shiftCards(cards)` —
/// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:925`,
/// Q1760 — size 15): the per-card forEach with the two STRICT
/// boundary compares («left»/«right» literals VERBATIM; the empty
/// string → removeAttribute «shift») — the i64 indices carry the
/// -1 sentinel (the update_drag sibling indexes with usize; the
/// sentinel corner is CORE here — probe P3 witnesses). The sole
/// callsite is inside #updateDrag (:899, the guard-branch).
pub fn shift_cards(
    drag_index: i64,
    drop_index: i64,
    cards: &[u64],
    mut set_card_attr: impl FnMut(u64, &str, &str),
    mut remove_card_attr: impl FnMut(u64, &str),
) {
    // JS: cards.forEach((card, i) => { — the ordered port-side
    // iteration (enumerate; the forEach order is the leg order).
    for (i, card) in cards.iter().enumerate() {
        // The index binds ONCE (the `i as i64 <` cast-then-compare
        // trips a rustc parse ambiguity — FINDINGS B216 lesson).
        let idx = i as i64;
        // JS: let shift = ""; if (this.#dragIndex < i && i <=
        // this.#dropIndex) { shift = "left"; } else if
        // (this.#dropIndex <= i && i < this.#dragIndex) { shift =
        // "right"; } — the two STRICT compares (the -1/-1
        // sentinel pair → ALL removes — probe P3).
        let shift = if drag_index < idx && idx <= drop_index {
            "left"
        } else if drop_index <= idx && idx < drag_index {
            "right"
        } else {
            ""
        };
        // JS: if (shift) { card.setAttribute("shift", shift); }
        // else { card.removeAttribute("shift"); } — the truthy
        // string guard (the empty string removes; BOTH literals
        // VERBATIM).
        if !shift.is_empty() {
            set_card_attr(*card, "shift", shift);
        } else {
            remove_card_attr(*card, "shift");
        }
    }
}

/// Clean-room port: the pointer-up drag finisher (`async
/// #onPointerUp(event, workspace)` —
/// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:941`,
/// Q1762 — size 27): the STRICT -1 sentinel guard + the capture
/// release + the UNCONDITIONAL cancelAnimationFrame (null/0 → the
/// DOM no-op but the CALL happens) + the frame-null write + the
/// moved short-circuit (drop !== drag && type === «pointerup») +
/// the -1 resets + the list «no-transition» attr + the
/// reorder-then-await branch + the per-card cleanup loop + the
/// rAF-promise await + the attr removal — 17/15 legs (probe P4
/// witnesses). JS ASYNC: the TWO await points (updateComplete +
/// the rAF promise) are linearized as seams — a `pub async fn`
/// with no await in the body would trip clippy::unused_async; the
/// host wires the real waits. The callsites are the template
/// lambda wrappers :1051/:1052 (@pointerup/@pointercancel).
#[allow(clippy::too_many_arguments)]
pub fn on_pointer_up(
    drag_index: i64,
    drop_index: i64,
    pointer_id: u64,
    event_type: &str,
    workspace_uuid: u64,
    scroll_frame: Option<u64>,
    cards: &[u64],
    release_pointer_capture: impl FnOnce(u64),
    cancel_frame: impl FnOnce(Option<u64>),
    write_scroll_frame_null: impl FnOnce(),
    write_drag_index: impl FnOnce(i64),
    write_drop_index: impl FnOnce(i64),
    query_list: impl FnOnce(&str) -> u64,
    set_list_attr: impl FnOnce(u64, &str, &str),
    reorder_workspace: impl FnOnce(u64, i64),
    await_update: impl FnOnce(),
    mut remove_card_attr: impl FnMut(u64, &str),
    mut write_card_translate: impl FnMut(u64, &str),
    await_frame: impl FnOnce(),
    remove_list_attr: impl FnOnce(u64, &str),
) {
    // JS: if (this.#dragIndex === -1) { return; } — the STRICT
    // sentinel (probe P4 sentinel witness).
    if drag_index == -1 {
        return;
    }
    // JS: event.currentTarget.releasePointerCapture(event
    // .pointerId);
    release_pointer_capture(pointer_id);
    // JS: cancelAnimationFrame(this.#scrollFrame); —
    // UNCONDITIONAL (the null/0 handles are DOM no-ops but the
    // CALL happens — probe P4 null/zero witnesses).
    cancel_frame(scroll_frame);
    // JS: this.#scrollFrame = null;
    write_scroll_frame_null();
    // JS: const moved = this.#dropIndex !== this.#dragIndex &&
    // event.type === "pointerup"; — the STRICT pair + the VERBATIM
    // event-type literal (probe P4: equal → NOT moved; the
    // pointercancel type → NOT moved).
    let moved = drop_index != drag_index && event_type == "pointerup";
    // JS: const dropIndex = this.#dropIndex; — the read BEFORE
    // the -1 writes (the port captures it first).
    let drop = drop_index;
    // JS: this.#dragIndex = -1; this.#dropIndex = -1;
    write_drag_index(-1);
    write_drop_index(-1);
    // JS: const list = this.#list; list.setAttribute
    // ("no-transition", "true"); — the getter + BOTH literals
    // VERBATIM.
    let list = query_list(".zen-library-spaces");
    set_list_attr(list, "no-transition", "true");
    // JS: if (moved) { gZenWorkspaces.reorderWorkspace
    // (workspace.uuid, dropIndex); await this.updateComplete; }
    // — the fire-and-forget reorder (NOT awaited itself) + the
    // FIRST await point (linearized seam).
    if moved {
        reorder_workspace(workspace_uuid, drop);
        await_update();
    }
    // JS: for (const card of this.#cards) { card
    // .removeAttribute("dragging"); card.removeAttribute
    // ("shift"); card.style.translate = ""; } — the 3-leg loop
    // (the literals VERBATIM; the empty translate string).
    for card in cards {
        remove_card_attr(*card, "dragging");
        remove_card_attr(*card, "shift");
        write_card_translate(*card, "");
    }
    // JS: await new Promise(resolve => requestAnimationFrame
    // (resolve)); — the SECOND await point (the rAF promise —
    // linearized seam).
    await_frame();
    // JS: list.removeAttribute("no-transition");
    remove_list_attr(list, "no-transition");
}

// --- B217: the library-width/sizing family (ZenLibrarySpacesSection.mjs
// --- :286/:309/:313/:318) — Q1727/Q1728/Q1729/Q1730 — 4 ports
// --- (tail of sections/spaces.rs; glob re-export carries them —
// --- B211-B214 pattern). Sizes 17/17/5/5 exceed the easy proxy —
// --- flat-family default (the bodies are LINEAR width/sizing
// --- sequences; probe b217_probe.js PROBE_OK). The closure
// --- DEFINITIONS inside markResizing (:313/:318) are separate
// --- queue rows (done/onEnd) — the ports receive the handles
// --- host-side. GENERIC-NAME note: `done`/`on_end` are the
// --- camel-split canons (single words) — collision-free repo-wide
// --- at B217 time; a future collision follows the B167/B179/B215
// --- own-module precedent.

/// Clean-room port: the library-width updater (`#updateLibraryWidth()` —
/// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:286`,
/// Q1727 — size 17): the OPTIONAL library chain («#zen-library-side»
/// VERBATIM — None → the side seam is NEVER called) + the list
/// query (runs BEFORE the guard) + the TRIPLE guard + the width
/// template «{sum}px» (left-to-right sum; the B214 cards_width/
/// plus_button_width siblings via the seams) + the STRICT
/// getPropertyValue equality guard («--zen-library-content-width»
/// VERBATIM) + the markResizing delegation — 8 legs on the full
/// path (probe P1 witnesses). The leading-`#` dropped (B171).
#[allow(clippy::too_many_arguments)]
pub fn update_library_width(
    library: Option<u64>,
    hidden: bool,
    query_side: impl FnOnce(u64, &str) -> Option<u64>,
    query_list: impl FnOnce(&str) -> Option<u64>,
    bounds_width: impl FnOnce(u64) -> f64,
    cards_width: impl FnOnce(u64) -> f64,
    plus_button_width: impl FnOnce() -> f64,
    get_property: impl FnOnce(u64, &str) -> String,
    set_property: impl FnOnce(u64, &str, String),
    mark_resizing: impl FnOnce(),
) {
    // JS: const side = this.library?.querySelector("#zen-library-side");
    // — the OPTIONAL chain (None → the seam NEVER called —
    // probe P1 null-lib witness; the B215 optional-chain shape).
    let side = match library {
        Some(lib) => query_side(lib, "#zen-library-side"),
        None => None,
    };
    // JS: const list = this.querySelector(".zen-library-spaces"); —
    // the list query RUNS BEFORE the guard (even when the
    // library is null — probe P1 witness).
    let list = query_list(".zen-library-spaces");
    // JS: if (!side || !list || this.hidden) { return; } — the
    // TRIPLE guard (the left-to-right short-circuit; the queries
    // already ran — the guard has no side effects).
    let side_handle = match side {
        Some(v) => v,
        None => return,
    };
    let list_handle = match list {
        Some(v) => v,
        None => return,
    };
    if hidden {
        return;
    }
    // The library is SOME post-guard (the side came from it) —
    // the defensive re-extraction (the unreachable arm; B193
    // no-panic).
    let library_handle = match library {
        Some(v) => v,
        None => return,
    };
    // JS: const sideWidth = window.windowUtils
    // .getBoundsWithoutFlushing(side).width;
    let side_width = bounds_width(side_handle);
    // JS: const width = `${sideWidth + this.#cardsWidth(list) +
    // this.#plusButtonWidth()}px`; — the left-to-right sum + the
    // VERBATIM suffix «px» (the B214 siblings via the seams; the
    // f64-Display corner — the B215 quirk).
    let width = format!(
        "{}px",
        side_width + cards_width(list_handle) + plus_button_width()
    );
    // JS: if (this.library.style.getPropertyValue
    // ("--zen-library-content-width") === width) { return; } —
    // the STRICT equality guard (the literal VERBATIM; the
    // near-miss case «350PX» does NOT match — probe P1).
    if get_property(library_handle, "--zen-library-content-width") == width {
        return;
    }
    // JS: this.library.style.setProperty("--zen-library-content-width", width);
    set_property(library_handle, "--zen-library-content-width", width);
    // JS: this.#markResizing(); — the Q1728 sibling delegation.
    mark_resizing();
}

/// Clean-room port: the sizing marker (`#markResizing()` —
/// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:309`,
/// Q1728 — size 17): the library handle (host-injected — NO
/// optional chain HERE, unlike the update sibling) + the
/// «sizing»/«true» attr + the timer clear + the «transitionend»
/// listener + the SIZING_FALLBACK_MS 600 timer schedule — 4 legs
/// (the closure DEFINITIONS :313/:318 are host wiring — the
/// done/on_end ports receive the handles; probe P2). The
/// leading-`#` dropped (B171).
pub fn mark_resizing(
    library: u64,
    set_attr: impl FnOnce(u64, &str, &str),
    clear_timer: impl FnOnce(),
    add_listener: impl FnOnce(u64, &str),
    schedule_timer: impl FnOnce(u64),
) {
    // JS: library.setAttribute("sizing", "true"); — BOTH literals
    // VERBATIM.
    set_attr(library, "sizing", "true");
    // JS: window.clearTimeout(this.#sizingTimer);
    clear_timer();
    // JS: library.addEventListener("transitionend", onEnd); — the
    // onEnd handle is host-side (the Q1730 port).
    add_listener(library, "transitionend");
    // JS: this.#sizingTimer = window.setTimeout(done,
    // SIZING_FALLBACK_MS); — the VERBATIM constant 600 (:21);
    // the done callback + the handle store are host-side.
    schedule_timer(600);
}

/// Clean-room port: the sizing finisher closure (`const done =
/// () => {...}` — `src/zen/library/sections/ZenLibrarySpacesSection.mjs:313`,
/// Q1729 — size 5): the timer clear + the «sizing» attr removal +
/// the «transitionend» listener removal (the onEnd handle is
/// host-side) — 3 legs (probe P3). The GENERIC canon name
/// (camel-split single word — collision-free at B217 time;
/// FINDINGS note). The queue row head is the closure DEFINITION
/// (the inner-closure port — the markResizing family).
pub fn done(
    library: u64,
    clear_timer: impl FnOnce(),
    remove_attr: impl FnOnce(u64, &str),
    remove_listener: impl FnOnce(u64, &str),
) {
    // JS: window.clearTimeout(this.#sizingTimer);
    clear_timer();
    // JS: library.removeAttribute("sizing"); — the VERBATIM literal.
    remove_attr(library, "sizing");
    // JS: library.removeEventListener("transitionend", onEnd); — the
    // VERBATIM literal.
    remove_listener(library, "transitionend");
}

/// Clean-room port: the transitionend filter closure
/// (`const onEnd = event => {...}` —
/// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:318`,
/// Q1730 — size 5): the STRICT target reference equality + the
/// «width» property-name literal + the && short-circuit + the
/// done delegation — 0/1 legs (probe P4 witnesses: the target
/// mismatch / the property mismatch / the near-case «Width» all
/// silent). The GENERIC canon name (collision-free at B217
/// time). The queue row head is the closure DEFINITION.
pub fn on_end(event_target: u64, library: u64, property_name: &str, done_handler: impl FnOnce()) {
    // JS: if (event.target === library && event.propertyName ===
    // "width") { done(); } — the STRICT reference equality + the
    // VERBATIM «width» literal + the && short-circuit (the done
    // delegation — the host wires the Q1729 port).
    if event_target == library && property_name == "width" {
        done_handler();
    }
}

// --- B218: the fill-pipeline family (ZenLibrarySpacesSection.mjs
// --- :461/:480/:500/:599) — Q1737/Q1738/Q1739/Q1742 — 4 ports
// --- (tail of sections/spaces.rs; glob re-export carries them —
// --- B211-B217 pattern). Sizes 11/13/24/11 (animateRows — medium
// --- bucket >20) — flat-family default (QUESTIONS #12/#13
// --- precedent; the bodies are LINEAR drain/build/slide sequences;
// --- probe b218_probe.js PROBE_OK). The gReduceMotion /
// --- gZenUIManager ambient reads of animateRows are host-injected
// --- (the reduce-motion bool + the animate seam).

/// Clean-room port: the pending-group drain (`#fillGroups()` —
/// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:461`,
/// Q1737 — size 11): the while-shift loop over the pending pairs +
/// the Q1742 copyFolderIcon delegation + the inner-children loop
/// with the «zen-tab-group-start» class filter + the appendCopy
/// delegation — legs: shift / copyFolderIcon / classContains per
/// child / appendCopy per non-start child (probe P4). The
/// leading-`#` dropped (B171).
pub fn fill_groups(
    mut shift_pending: impl FnMut() -> Option<(u64, u64)>,
    mut copy_folder_icon: impl FnMut(u64),
    inner_children: impl Fn(u64) -> Vec<u64>,
    class_contains: impl Fn(u64, &str) -> bool,
    mut append_copy: impl FnMut(u64, u64),
) {
    // JS: while (this.#pendingGroups.length) { — the drain loop
    // (the shift seam returns the {copy, inner} pair or signals
    // the end — probe P4 empty witness).
    while let Some((copy, inner)) = shift_pending() {
        // JS: const { copy, inner } = this.#pendingGroups.shift();
        // — the destructured pair (host-side shape).
        // JS: this.#copyFolderIcon(copy); — the Q1742 sibling
        // delegation (BEFORE the children loop).
        copy_folder_icon(copy);
        // JS: for (const child of inner.children) { — the children
        // loop (the order preserved).
        for child in inner_children(inner) {
            // JS: if (!child.classList.contains("zen-tab-group-start")) {
            // this.#appendCopy(copy, child); } — the VERBATIM class
            // literal passes through the seam (the port owns it).
            if !class_contains(child, "zen-tab-group-start") {
                append_copy(copy, child);
            }
        }
    }
}

/// Clean-room port: the row-position map builder
/// (`#rowPositions(strip)` —
/// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:480`,
/// Q1738 — size 13): the «tab, .tab-group-label-container» query +
/// the id-chain `row.id || row.closest("[id]")?.id` (the ||
/// short-circuit — the closest seam NEVER called when the own id
/// is present) + the truthiness guard + the rect + the set — legs:
/// queryRows / rowId per row / closest per id-less row / rect +
/// set per id'd row (probe P1). The Map return is the host Vec.
/// The leading-`#` dropped (B171).
pub fn row_positions(
    query_rows: impl FnOnce(&str) -> Vec<u64>,
    row_id: impl Fn(u64) -> Option<u64>,
    closest_id: impl Fn(u64, &str) -> Option<u64>,
    get_rect: impl Fn(u64) -> (f64, f64),
) -> Vec<(u64, f64, f64)> {
    // JS: const positions = new Map(); — the host-side accumulator.
    let mut positions: Vec<(u64, f64, f64)> = Vec::new();
    // JS: for (const row of strip.querySelectorAll("tab, .tab-group-label-container"))
    // — the VERBATIM selector passes through the seam.
    for row in query_rows("tab, .tab-group-label-container") {
        // JS: const id = row.id || row.closest("[id]")?.id; — the
        // || short-circuit (the closest seam is NEVER called when
        // the own id is Some — probe P1 row-1 witness).
        let id = match row_id(row) {
            Some(v) => Some(v),
            None => closest_id(row, "[id]"),
        };
        // JS: if (id) { ... } — the truthiness guard (None =
        // falsy: undefined/empty — probe P1 row-3 witness).
        if let Some(id) = id {
            // JS: const rect = row.getBoundingClientRect();
            let (left, top) = get_rect(row);
            // JS: positions.set(id, { left: rect.left, top: rect.top });
            positions.push((id, left, top));
        }
    }
    // JS: return positions; — the Map (the host Vec).
    positions
}

/// Clean-room port: the FLIP row animator (`#animateRows(strip, before)` —
/// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:500`,
/// Q1739 — size 24): the ambient gReduceMotion guard + the
/// «tab, .tab-group-label-container» query + the id-chain + the
/// before.get guard + the rect + the dx/dy + the JS-truthiness
/// `if (dx || dy)` (0 / -0 / NaN all FALSY → NO animate — the
/// B218 quirk pin) + the elementAnimate with the VERBATIM 180 +
/// «ease-out» literals — legs: queryRows / rowId / closest / rect /
/// animate (probe P2). The gReduceMotion / gZenUIManager ambient
/// reads are host-injected. The leading-`#` dropped (B171).
pub fn animate_rows(
    reduce_motion: bool,
    query_rows: impl FnOnce(&str) -> Vec<u64>,
    row_id: impl Fn(u64) -> Option<u64>,
    closest_id: impl Fn(u64, &str) -> Option<u64>,
    before_get: impl Fn(u64) -> Option<(f64, f64)>,
    get_rect: impl Fn(u64) -> (f64, f64),
    animate: impl Fn(u64, f64, f64, u64, &str),
) {
    // JS: if (gReduceMotion) { return; } — the ambient guard
    // (host-injected; ZERO legs — probe P2 reduce witness).
    if reduce_motion {
        return;
    }
    // JS: for (const row of strip.querySelectorAll("tab, .tab-group-label-container"))
    for row in query_rows("tab, .tab-group-label-container") {
        // JS: const id = row.id || row.closest("[id]")?.id; — the
        // || short-circuit (the B218 row_positions sibling shape).
        let id = match row_id(row) {
            Some(v) => Some(v),
            None => closest_id(row, "[id]"),
        };
        // JS: const old = id && before.get(id); — the && chain
        // (a falsy id → a falsy old — the None shape).
        let old = match id {
            Some(id) => before_get(id),
            None => None,
        };
        // JS: if (!old) { continue; } — the falsy guard (BEFORE
        // the rect — probe P2 miss/no-id witnesses: the rect is
        // NEVER fetched without an old).
        let (old_left, old_top) = match old {
            Some(v) => v,
            None => continue,
        };
        // JS: const rect = row.getBoundingClientRect();
        let (rect_left, rect_top) = get_rect(row);
        // JS: const dx = old.left - rect.left; const dy = old.top - rect.top;
        // — the left-to-right subtraction.
        let dx = old_left - rect_left;
        let dy = old_top - rect_top;
        // JS: if (dx || dy) { — the JS TRUTHINESS: 0, -0 and NaN
        // are all FALSY → NO animate (the B218 quirk pin; the
        // Rust `!= 0.0` alone would mis-fire on NaN).
        let dx_truthy = dx != 0.0 && !dx.is_nan();
        let dy_truthy = dy != 0.0 && !dy.is_nan();
        if dx_truthy || dy_truthy {
            // JS: gZenUIManager.elementAnimate(row, { x: [dx, 0],
            // y: [dy, 0] }, { duration: 180, easing: "ease-out" });
            // — the VERBATIM 180 + «ease-out» literals pass
            // through the seam (the port owns them).
            animate(row, dx, dy, 180, "ease-out");
        }
    }
}

/// Clean-room port: the folder-icon copier (`#copyFolderIcon(copy)` —
/// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:599`,
/// Q1742 — size 11): the icon query + the OPTIONAL realElements
/// chain (the get RUNS unconditionally; the ?.querySelector is the
/// optional leg) + the BOTH-icons guard + the children spread +
/// the deep clone + the replaceChildren — legs: queryIcon /
/// realGet / realQueryIcon / children / clone×N / replaceChildren
/// (probe P3). The leading-`#` dropped (B171).
pub fn copy_folder_icon(
    copy: u64,
    query_icon: impl FnOnce(u64, &str) -> Option<u64>,
    real_elements_get: impl FnOnce(u64) -> Option<u64>,
    real_query_icon: impl FnOnce(u64, &str) -> Option<u64>,
    children: impl FnOnce(u64) -> Vec<u64>,
    clone_node: impl Fn(u64) -> u64,
    replace_children: impl FnOnce(u64, Vec<u64>),
) {
    // JS: const icon = copy.querySelector(".tab-group-folder-icon");
    // — the VERBATIM selector passes through the seam.
    let icon = query_icon(copy, ".tab-group-folder-icon");
    // JS: const realIcon = this.#realElements.get(copy)
    // ?.querySelector(".tab-group-folder-icon"); — the get RUNS
    // unconditionally; the ?.querySelector is the OPTIONAL leg
    // (get-None → NEVER called — probe P3 no-real witness).
    let real_icon = match real_elements_get(copy) {
        Some(real) => real_query_icon(real, ".tab-group-folder-icon"),
        None => None,
    };
    // JS: if (icon && realIcon) { ... } — the BOTH-icons guard
    // (probe P3 no-icon / no-real-icon witnesses: the real legs
    // STILL ran before the guard).
    if let (Some(icon), Some(real_icon)) = (icon, real_icon) {
        // JS: icon.replaceChildren(...[...realIcon.children].map
        // (child => child.cloneNode(true))); — the children spread
        // + the deep clone per child (the order preserved) + the
        // replaceChildren (the empty-children corner — probe P3).
        // (The explicit loop — the FnOnce clone_node seam cannot be
        // captured by the map closure.)
        let mut clones: Vec<u64> = Vec::new();
        for child in children(real_icon) {
            clones.push(clone_node(child));
        }
        replace_children(icon, clones);
    }
}
