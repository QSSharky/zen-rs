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
