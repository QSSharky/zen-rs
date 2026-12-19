// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

use super::zen_library::ZenLibrary;

// --- B377: the ZenLibrary dense-4 section (Q1356/Q1371/Q1391/
//     Q1392 — ZenLibrary.mjs; the restore/stop-swipe/section-
//     hooks family — the B323 lifecycle-cluster siblings; the
//     instance hop host-side + the field-writer/state seams
//     (B323/B188/keep_open_while precedents); the struct KEPT
//     UNTOUCHED. ДОМ = library_ops.rs (ops-конвенция
//     B359/B360/B375/B376) — ВЫНУЖДЁННО: dup-гейт (check-
//     duplicates, same-file canonical scan) КОНФЛИКТУЕТ с
//     impl-стабом tell_section (zen_library.rs:74) — тот же
//     канон-имя в ОДНОМ файле = дубль; прецедент toggle_tab_hidden
//     (impl-метод + free-fn в РАЗНЫХ файлах). Q1367 swipeReset
//     DEFERRED — the queue's own canonical-name-collision note:
//     the swipe_reset name is ALREADY a DONE port (Q2571
//     ZenSpaceAddSwipe — B322), so a second one would cp-HashSet
//     dedup (no +1) AND confuse the audit attribution. Q1383
//     handleEvent (×5 free-fn names), Q1390 updated (×2 sections
//     glob chain), Q1361 toggle (attribution unconfirmed,
//     body-sim 0.10) — deferred.)

/// Clean-room port: `#restoreWindowButtons()` (Q1356 — `src/zen/
/// library/ZenLibrary.mjs:437-453`, size 16, private `#` → plain
/// fn convention — B171): the adopted-buttons guard (:438-440 —
/// `!this.#hasAdoptedButtons` early return; the field presence
/// IS the observable — the SAME expression as the Q1050
/// has_adopted_buttons port, inlined — NO direct cross-port
/// call, the B320 precedent); the gZenVerticalTabsManager.
/// actualWindowButtons FFI read rides HOST-SIDE as the plain
/// parameter (the covers_window_buttons precedent — the SAME
/// FFI manager); the redundant inner `if` (:443 — ALWAYS true
/// after the guard; the JS mirror keeps it) — the fields copy
/// out (the struct borrow ends with the block — NLL);
/// clone.remove (:444) FIRST; the isNext TRUTHINESS (:445-449 —
/// the NODE domain: a node is always truthy, null falsy —
/// `Some(_)` → before, `None` → after; the instance-handle
/// falsy-0 mirror of the B323 close does NOT apply here — a
/// node handle is never JS-falsy); the sibling `expect` (the
/// JS `sibling.before` on a NULL sibling would TypeError — the
/// crash is NOT portable, panic! FORBIDDEN — the host
/// invariant: the adopt side always sets a sibling, `:414-418`
/// `nextSibling || previousSibling`); the `= null` write (:450 —
/// INSIDE the redundant if; equivalent AFTER the guard — the
/// write rides after the block, NLL forces the copy-out).
/// QUIRKS (probe b377_probe.js 38/38): null-adopted SILENT (R1),
/// before-leg (R2), after-leg (R3), remove-before-insert (R4),
/// actual/sibling/clone ride verbatim (R5-R7), null-last (R8).
/// Legs: 0-3 (probe R1-R8 witnesses).
pub fn restore_window_buttons(
    library: &mut ZenLibrary,
    actual_window_buttons: u64,
    remove_clone: impl FnOnce(u64),
    insert_before: impl FnOnce(u64, u64),
    insert_after: impl FnOnce(u64, u64),
) {
    // JS :438-440 — if (!this.#hasAdoptedButtons) { return; }
    if library.original_buttons_next_sibling.is_none() {
        return;
    }
    // JS :442 — const realButtons =
    // gZenVerticalTabsManager.actualWindowButtons; — host-side
    // (covers_window_buttons precedent; the parameter IS the
    // read).
    // JS :443 — if (this.#originalButtonsNextSibling) — the
    // redundant inner if (always true after the guard).
    if let Some(adopted) = &library.original_buttons_next_sibling {
        // The field copy-out (Copy fields — the borrow ends
        // with the block, NLL).
        let (is_next, sibling, clone) = (adopted.is_next, adopted.sibling, adopted.clone);
        // JS :444 — this.#originalButtonsNextSibling.clone.remove();
        remove_clone(clone);
        // JS :445-449 — the sibling before/after (the null
        // sibling would TypeError in the JS — NOT portable).
        let sibling =
            sibling.expect("adopted sibling node — the JS would TypeError on null (not portable)");
        // JS: the isNext truthiness — the NODE domain (a node
        // is always truthy; null falsy).
        match is_next {
            Some(_) => insert_before(sibling, actual_window_buttons),
            None => insert_after(sibling, actual_window_buttons),
        }
    }
    // JS :450 — this.#originalButtonsNextSibling = null;
    library.original_buttons_next_sibling = None;
}

/// Clean-room port: `static stopSwipe(direction)` (Q1371 — `src/
/// zen/library/ZenLibrary.mjs:759-774`, size 15, PUBLIC static
/// class method → plain fn convention — B360): the getInstance
/// hop is host-side (the B323 singleton plumbing — the handle
/// domain is TOTAL, u64); the #libraryOnRight read rides
/// HOST-EXTRACT (the ready_swipe_open_library precedent — the
/// static-getter bool); the sign flip (:761-763 — `direction =
/// direction * -1` under the right-side); the target `Math.max(
/// -direction, 0)` (:765 — the chrome.rs `.max()` mirror; the
/// NaN/-0 DIVERGENCE is a RECORDED quirk, NOT mirrored — the
/// host domain is the realistic ±1 swipe numbers: JS Math.max
/// propagates NaN, Rust f64::max absorbs it); the animate seam
/// (STATIC `this.animateProgress` — the close precedent); the
/// endSwipeAction seam (the instance handle — the
/// swipe_animation_end precedent; the Q1373 NS body unknown);
/// the #shouldUnfreezeSwipe write FALSE (the keep_open_while
/// `&mut bool` precedent); the #isOpen read LAST via the seam
/// (ORDER-SENSITIVE — the endSwipeAction leg could mutate it,
/// the unknown NS body — the B188 field-reader mirror; the
/// on_tab_open host-extract would read BEFORE the write — the
/// wrong position). QUIRKS (probe b377_probe.js 38/38): the
/// flip legs (W1-W4), handle rides (W5), write false (W6),
/// return rides get_is_open (W7), the animate→end→set→get
/// order (W8), the clamp (W9). Legs: 1 (probe W1-W9
/// witnesses).
pub fn stop_swipe(
    instance: u64,
    library_on_right: bool,
    direction: f64,
    animate_progress: impl FnOnce(f64),
    end_swipe_action: impl FnOnce(u64),
    should_unfreeze_swipe: &mut bool,
    get_is_open: impl FnOnce() -> bool,
) -> bool {
    // JS :761-763 — if (lib.#libraryOnRight) {
    //     direction = direction * -1;
    // }
    // — the negation `-direction` is the IEEE-exact mirror of
    // `direction * -1` (clippy mul_neg — the sign XOR is the
    // same for every input incl. ±0.0/NaN).
    let direction = if library_on_right {
        -direction
    } else {
        direction
    };
    // JS :765 — const target = Math.max(-direction, 0);
    let target = (-direction).max(0.0);
    // JS :766 — this.animateProgress(target);
    animate_progress(target);
    // JS :767 — lib.#endSwipeAction();
    end_swipe_action(instance);
    // JS :769 — lib.#shouldUnfreezeSwipe = false;
    *should_unfreeze_swipe = false;
    // JS :771 — return lib.#isOpen;
    get_is_open()
}

/// Clean-room port: `#tellSection(hook)` (Q1391 — `src/zen/
/// library/ZenLibrary.mjs:1089-1095`, size 7, private `#` →
/// plain fn convention — B171): the `this._content?.children ??
/// []` list rides HOST-SIDE (the struct carries no `_content`
/// field — the B188 KEPT-UNTOUCHED convention; `?? []` — the
/// null-content leg answers the EMPTY list); the
/// `section.dataset?.section` read rides the section_of seam
/// (Option — None = the absent dataset); the match `=== this.
/// activeTab` (:1091 — activeTab HOST-EXTRACT as &str; the
/// None leg is SILENT — `undefined === activeTab` is FALSE,
/// even for an empty activeTab — the T4 quirk; `Some("")` vs
/// `""` MATCHES — the === truthiness, NOT the falsy skip —
/// that skip is the Q1392 leg ONLY, the T8/T7 asymmetry); the
/// dynamic optional call `section[hook]?.()` (:1092 — the hook
/// string is a PARAMETER (the JSDoc literals
/// "onLibraryOpening"/"onLibraryClosing" ride the CALLER side —
/// the B323 focus_active_section precedent passes
/// "onLibraryOpened" through ITS seam); the method resolution
/// and the `?.` optional call ride the call_hook seam (an absent
/// method is a host-side no-op). QUIRKS (probe b377_probe.js
/// 38/38): empty silent (T1), match calls (T2), mismatch
/// silent (T3), undefined silent (T4), hook rides (T5), two
/// matches (T6), reads-all (T7), empty-match (T8). Legs: 0-1
/// per child (probe T1-T8 witnesses).
pub fn tell_section(
    active_tab: &str,
    hook: &str,
    children: &[u64],
    section_of: impl Fn(u64) -> Option<String>,
    call_hook: impl Fn(u64, &str),
) {
    // JS :1090 — for (const section of this._content?.children
    // ?? []) — the children list rides host-side.
    for &section in children {
        // JS :1091 — if (section.dataset?.section ===
        // this.activeTab) — the None leg (undefined) NEVER
        // matches (the === quirk — T4).
        if section_of(section).is_some_and(|id| id == active_tab) {
            // JS :1092 — section[hook]?.();
            call_hook(section, hook);
        }
    }
}

/// Clean-room port: `#updateMountedSections()` (Q1392 — `src/
/// zen/library/ZenLibrary.mjs:1097-1112`, size 15, private `#`
/// → plain fn convention — B171): the SAME host-side children
/// list + section_of seam as the Q1391 sibling; the `if (!id)
/// continue` (:1100-1102 — the TRUTHINESS skip: undefined AND
/// "" BOTH skip — the empty dataset value is falsy — the M7
/// quirk, NOT the Q1391 match leg); showing === (:1103 — the
/// activeTab host-extract); wasShowing hasAttribute("showing")
/// (:1104 — the «showing» literal IN the port, B115 — the seam
/// carries it); hidden = !showing (:1105) FIRST; toggleAttribute
/// ("showing", showing) (:1106) SECOND; the change leg (:1108-
/// 1110 — `showing !== wasShowing` picks onShown/onHidden — the
/// METHOD SELECTION is IN the port; the `?.call(section)`
/// optional call rides the seams — an absent method is a
/// host-side no-op). 8 параметров — #[allow(
/// clippy::too_many_arguments)] (the B371/B376 8-parameter
/// precedent). QUIRKS (probe b377_probe.js 38/38): empty silent
/// (M1), match-was-true no-hook (M2), match-was-false → onShown
/// (M3), mismatch-was-false no-hook (M4), mismatch-was-true →
/// onHidden (M5), undefined skip (M6), empty skip (M7), literal
/// rides ×2 (M8), per-section order (M9), the interleave (M10).
/// Legs: 0-4 per child (probe M1-M10 witnesses).
#[allow(clippy::too_many_arguments)]
pub fn update_mounted_sections(
    active_tab: &str,
    children: &[u64],
    section_of: impl Fn(u64) -> Option<String>,
    has_showing: impl Fn(u64, &str) -> bool,
    set_hidden: impl Fn(u64, bool),
    toggle_showing: impl Fn(u64, &str, bool),
    call_shown: impl Fn(u64),
    call_hidden: impl Fn(u64),
) {
    // JS :1098 — for (const section of this._content?.children
    // ?? []) — the children list rides host-side.
    for &section in children {
        // JS :1099-1102 — const id = section.dataset?.section;
        // if (!id) { continue; } — the TRUTHINESS skip: the
        // None leg (undefined) AND the empty string BOTH skip.
        let Some(id) = section_of(section) else {
            continue;
        };
        if id.is_empty() {
            continue;
        }
        // JS :1103 — const showing = id === this.activeTab;
        let showing = id == active_tab;
        // JS :1104 — const wasShowing =
        // section.hasAttribute("showing");
        let was_showing = has_showing(section, "showing");
        // JS :1105 — section.hidden = !showing;
        set_hidden(section, !showing);
        // JS :1106 — section.toggleAttribute("showing",
        // showing);
        toggle_showing(section, "showing", showing);
        // JS :1108-1110 — if (showing !== wasShowing) {
        // (showing ? section.onShown : section.onHidden)?.call(
        // section); }
        if showing != was_showing {
            if showing {
                call_shown(section);
            } else {
                call_hidden(section);
            }
        }
    }
}
