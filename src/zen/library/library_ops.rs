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

// --- B236: the ZenLibrary «sidebar pairs» section (Q1374/Q1375/
//     Q1378/Q1379 — ZenLibrary.mjs :810/:825/:857/:869; the
//     wrapper-gesture attach/detach pair + the sidebar-commands
//     hold/release pair — TWO SYMMETRIC pairs, the B232/B235
//     precedent). ДОМ = library_ops.rs (ops-конвенция
//     B359/B360/B375/B376/B377 — тот же файл, struct KEPT
//     UNTOUCHED: полей #wrapperSwipeAttached/#disabledCommands в
//     скаффолдинге НЕТ — состояние едет ЗНАЧЕНИЯМИ (вход/выход),
//     B235 carrier-прецедент). Clean-room; no original code
//     copied.

/// The VERBATIM `ZenLibrary.SIDEBAR_COMMANDS` list
/// (`ZenLibrary.mjs:849-852`) — the 2 command ids in source order
/// (the loop order is observable via the leg call order — probe
/// P3.4). File-LOCAL (private — not re-exported; the id literal
/// ALSO rides space_creation.rs — VERBATIM literals are shared
/// across ports, function names are not).
const SIDEBAR_COMMANDS: [&str; 2] = ["cmd_zenToggleSidebar", "cmd_zenToggleTabsOnRight"];

/// Clean-room port: the wrapper-gesture attacher
/// (`#attachWrapperToSwipe`, `src/zen/library/ZenLibrary.mjs:810-819`,
/// Q1374 — size 10, private `#` → plain fn convention — B171): the
/// state flag `#wrapperSwipeAttached` rides IN/OUT as a value (the
/// host wires the field); the guard `if (this.#wrapperSwipeAttached)
/// { return; }` (:811-813 — the EARLY return keeps the flag as-is —
/// probe P1.1); then the getElementById leg (:814 — the VERBATIM id
/// «zen-main-app-wrapper» — the HOST closure captures it; the port
/// passes no id) which RUNS EVEN WHEN the manager is None (:814
/// PRECEDES the ?.-check :815 — order quirk — probe P1.3); then
/// `window.gZenWorkspaces._swipeManager?.attachWorkspaceSwipeGestures(appWrapper)`
/// (:815-817 — the manager is Option: null/undefined SKIPS the leg
/// — the ?.-chain; the appWrapper NULL RIDES — no guard on IT —
/// probe P1.4); then the flag write true (:818 — returned as the
/// new value). QUIRKS (recorded, NOT fixed): (1) the get-leg runs
/// before the ?.-check; (2) the null element flows into the leg;
/// (3) handle 0 is REAL (the B358 I10 precedent — probe P1.5);
/// (4) the `#`-private convention is DROPPED (B171). Probe
/// b236_probe.js P1.1-P1.6.
pub fn attach_wrapper_to_swipe(
    attached: bool,
    manager: Option<u64>,
    get_app_wrapper: impl FnOnce() -> Option<u64>,
    attach_gestures: impl FnOnce(u64, Option<u64>),
) -> bool {
    // JS :811-813 — if (this.#wrapperSwipeAttached) { return; }
    // — the early return keeps the flag (probe P1.1).
    if attached {
        return attached;
    }
    // JS :814 — const appWrapper =
    //     document.getElementById("zen-main-app-wrapper");
    // — the leg runs EVEN when manager is None (probe P1.3 — the
    // order quirk: the ?.-check is LATER, :815).
    let app_wrapper = get_app_wrapper();
    // JS :815-817 — window.gZenWorkspaces._swipeManager
    //     ?.attachWorkspaceSwipeGestures(appWrapper);
    // — the ?.-chain: manager None SKIPS the leg; the null element
    // RIDES (probe P1.4 — no guard on appWrapper).
    if let Some(m) = manager {
        attach_gestures(m, app_wrapper);
    }
    // JS :818 — this.#wrapperSwipeAttached = true;
    true
}

/// Clean-room port: the wrapper-gesture detacher
/// (`#detachWrapperOfSwipe`, `src/zen/library/ZenLibrary.mjs:825-834`,
/// Q1375 — size 10, private `#` → plain fn convention — B171): the
/// MIRROR of attach with the INVERTED guard — `if
/// (!this.#wrapperSwipeAttached) { return; }` (:826-828 — the early
/// return keeps the flag false — probe P2.1); the get-leg (:829 —
/// the SAME VERBATIM id) runs before the ?.-check (:830); the
/// detach leg (:830-832 — `detachWorkspaceSwipeGestures`); the flag
/// write false (:833 — returned). The early-return sides are
/// COMPLEMENTARY vs attach (attach early on true / detach early on
/// false — probe P2.4 — the B232 symmetric-pair precedent). QUIRKS:
/// the same four as attach (order / null element rides / handle 0
/// real / `#` dropped). Probe b236_probe.js P2.1-P2.6.
pub fn detach_wrapper_of_swipe(
    attached: bool,
    manager: Option<u64>,
    get_app_wrapper: impl FnOnce() -> Option<u64>,
    detach_gestures: impl FnOnce(u64, Option<u64>),
) -> bool {
    // JS :826-828 — if (!this.#wrapperSwipeAttached) { return; }
    // — the early return keeps the flag false (probe P2.1).
    if !attached {
        return attached;
    }
    // JS :829 — const appWrapper =
    //     document.getElementById("zen-main-app-wrapper");
    // — runs before the ?.-check (:830) — the attach mirror.
    let app_wrapper = get_app_wrapper();
    // JS :830-832 — window.gZenWorkspaces._swipeManager
    //     ?.detachWorkspaceSwipeGestures(appWrapper);
    // — the ?.-chain skip; the null element rides (probe P2.5).
    if let Some(m) = manager {
        detach_gestures(m, app_wrapper);
    }
    // JS :833 — this.#wrapperSwipeAttached = false;
    false
}

/// Clean-room port: the sidebar-commands holder
/// (`#holdSidebarCommands`, `src/zen/library/ZenLibrary.mjs:857-866`,
/// Q1378 — size 10, private `#` → plain fn convention — B171): the
/// RESET-before-loop (:858 — `this.#disabledCommands = [];` — a
/// re-hold REPLACES the collection, never accumulates — probe
/// P3.6); the loop over the VERBATIM `SIDEBAR_COMMANDS` (:859 —
/// the :849-852 list); per id: the getElementById leg (:860 — the
/// VERBATIM id rides the HOST closure); the `if (command &&
/// !command.hasAttribute("disabled"))` guard (:861 — the NULL-command
/// SKIP: hasAttribute NEVER runs on null — probe P3.2; the
/// already-disabled SKIP: no set, no collect — probe P3.3); then
/// setAttribute("disabled", "true") (:862 — the VERBATIM pair) +
/// the collect push (:863 — the collection order = the list order —
/// probe P3.1). RETURNS the fresh collection (the host writes it
/// into `#disabledCommands`). QUIRKS (recorded, NOT fixed): (1) the
/// reset-before-loop REPLACES; (2) null/already-disabled skip
/// silently; (3) handle 0 is REAL (B358 I10); (4) `#`-private
/// DROPPED (B171). Probe b236_probe.js P3.1-P3.7.
pub fn hold_sidebar_commands(
    mut get_command: impl FnMut(&'static str) -> Option<u64>,
    mut has_attribute: impl FnMut(u64, &'static str) -> bool,
    mut set_attribute: impl FnMut(u64, &'static str, &'static str),
) -> Vec<u64> {
    // JS :858 — this.#disabledCommands = []; — the RESET before
    // the loop (probe P3.6 — a re-hold replaces).
    let mut disabled = Vec::new();
    // JS :859-865 — for (const id of ZenLibrary.SIDEBAR_COMMANDS) {
    //     ... }
    for id in SIDEBAR_COMMANDS {
        // JS :860 — const command = document.getElementById(id);
        if let Some(command) = get_command(id) {
            // JS :861 — if (command && !command.hasAttribute("disabled")) {
            // — the null-command SKIP is the `command &&` leg (the
            // port models it with if-let; hasAttribute NEVER runs
            // on null — probe P3.2).
            if !has_attribute(command, "disabled") {
                // JS :862 — command.setAttribute("disabled", "true");
                set_attribute(command, "disabled", "true");
                // JS :863 — this.#disabledCommands.push(command);
                disabled.push(command);
            }
        }
    }
    disabled
}

/// Clean-room port: the sidebar-commands releaser
/// (`#releaseSidebarCommands`, `src/zen/library/ZenLibrary.mjs:869-874`,
/// Q1379 — size 6, private `#` → plain fn convention — B171): the
/// loop over the collected list (:870 — `#disabledCommands` rides
/// IN as a slice); per command: removeAttribute("disabled") (:871 —
/// UNCONDITIONAL: NO has-check — the ASYMMETRY vs hold, recorded
/// NOT fixed — probe P4.3); then the RESET after the loop (:873 —
/// `this.#disabledCommands = [];` — the port returns the EMPTY list
/// as the new value — probe P4.1/P4.2). The collected handles ride
/// unchanged, dups included (probe P4.3 — one leg call per entry;
/// 0 is REAL — B358 I10, probe P4.5). The hold/release round-trip:
/// release's input = hold's output EXACTLY (probe P4.4 — the pair
/// contract). Probe b236_probe.js P4.1-P4.6.
pub fn release_sidebar_commands(
    disabled: &[u64],
    mut remove_attribute: impl FnMut(u64, &'static str),
) -> Vec<u64> {
    // JS :870-872 — for (const command of this.#disabledCommands) {
    //     command.removeAttribute("disabled"); }
    for command in disabled {
        remove_attribute(*command, "disabled");
    }
    // JS :873 — this.#disabledCommands = [];
    Vec::new()
}

// --- B237: the ZenLibrary «cleanup trio + availability» section
//     (Q1354/Q1358/Q1359/Q1360 — ZenLibrary.mjs :396/:476/:494/:505;
//     the style-cleanup + idle-cleanup pair + availability
//     predicate). ДОМ = library_ops.rs (ops-конвенция
//     B359/B360/B375/B376/B377 — тот же файл, struct KEPT
//     UNTOUCHED: полей #cleanupTimer/#idleCleanup в скаффолдинге
//     НЕТ — состояние едет ЗНАЧЕНИЯМИ (вход/выход), B235/B236
//     carrier-прецедент). The timer callback body is HOST-SIDE
//     (the B205 schedule_close precedent). Clean-room; no
//     original code copied.

/// The VERBATIM `CLEANUP_DELAY_MS` constant (`ZenLibrary.mjs:39` —
/// 30000): the setTimeout delay of the idle-cleanup scheduling
/// (:491). File-LOCAL (private — not re-exported). The companion
/// `IDLE_CLEANUP_TIMEOUT_MS` (:40 — 2000) rides INSIDE the timer
/// callback body — host-side timer semantics (the B205 precedent),
/// so it is documented there and NOT declared here (an unused
/// file-local const would trip dead_code).
const CLEANUP_DELAY_MS: u64 = 30000;

/// Clean-room port: the idle-cleanup canceller
/// (`#cancelIdleCleanup`, `src/zen/library/ZenLibrary.mjs:494-503`,
/// Q1359 — size 10, private `#` → plain fn convention — B171): the
/// TWO guarded cancellations in source order — clearTimeout FIRST
/// (:495-498), cancelIdleCallback SECOND (:499-502) — each nulling
/// its field after the leg. The fields ride IN/OUT as values (the
/// B235/B236 carrier precedent — the JS method returns undefined;
/// the port returns the post-call pair). QUIRK (recorded NOT
/// fixed): the JS TRUTHINESS guards `if (this.#cleanupTimer)` —
/// handle 0 is FALSY and SKIPS (probe P1.5); the port models
/// PRESENCE — Some(0) RUNS the leg (the B358 I10 discipline).
/// Probe b237_probe.js P1.1-P1.6.
pub fn cancel_idle_cleanup(
    mut cleanup_timer: Option<u64>,
    mut idle_cleanup: Option<u64>,
    mut clear_timeout: impl FnMut(u64),
    mut cancel_idle_callback: impl FnMut(u64),
) -> (Option<u64>, Option<u64>) {
    // JS :495-498 — if (this.#cleanupTimer) {
    //     window.clearTimeout(this.#cleanupTimer);
    //     this.#cleanupTimer = null; }
    if let Some(timer) = cleanup_timer {
        clear_timeout(timer);
        cleanup_timer = None;
    }
    // JS :499-502 — if (this.#idleCleanup) {
    //     window.cancelIdleCallback(this.#idleCleanup);
    //     this.#idleCleanup = null; }
    if let Some(handle) = idle_cleanup {
        cancel_idle_callback(handle);
        idle_cleanup = None;
    }
    (cleanup_timer, idle_cleanup)
}

/// Clean-room port: the idle-cleanup scheduler
/// (`#scheduleIdleCleanup`, `src/zen/library/ZenLibrary.mjs:476-492`,
/// Q1358 — size 17, private `#` → plain fn convention — B171): the
/// :477 `this.#cancelIdleCleanup()` call rides as the
/// CLOSURE-INJECTION seam (the B368 hideToast precedent — the host
/// wires the cancel_idle_cleanup port above; the cancel's TIMER
/// output is overwritten by the :478 assignment — JS-faithful, the
/// IDLE output propagates — the seam contract). Then the
/// setTimeout (:478/:491) with the VERBATIM delay CLEANUP_DELAY_MS
/// (30000, :39). The timer callback body (:479-490) is HOST-SIDE
/// timer semantics (the B205 schedule_close precedent): on fire —
/// the timer field nulls (:479), requestIdleCallback with the
/// VERBATIM { timeout: IDLE_CLEANUP_TIMEOUT_MS } (2000, :40/:489)
/// (:480), and the idle body (:482-487 — idleCleanup null,
/// stylesLoaded null, contentMounted false, mounted = Set of
/// EXACTLY ONE element [activeTab], requestUpdate) — all witnessed
/// by probe P2.4-P2.6, NOT port-side. The synchronous output: the
/// set handle + the cancel seam's idle output. Probe
/// b237_probe.js P2.1-P2.6.
pub fn schedule_idle_cleanup(
    cleanup_timer: Option<u64>,
    idle_cleanup: Option<u64>,
    cancel_idle_cleanup: impl FnOnce(Option<u64>, Option<u64>) -> (Option<u64>, Option<u64>),
    set_timeout: impl FnOnce(u64) -> Option<u64>,
) -> (Option<u64>, Option<u64>) {
    // JS :477 — this.#cancelIdleCleanup(); — the guarded pair nulls
    // BOTH fields (:497/:501); the timer output is overwritten below
    // (probe P2.3), the idle output propagates (seam contract).
    let (_, idle_cleanup) = cancel_idle_cleanup(cleanup_timer, idle_cleanup);
    // JS :478-491 — this.#cleanupTimer = window.setTimeout(() => {
    //     this.#cleanupTimer = null; ... }, CLEANUP_DELAY_MS); — the
    // callback body is HOST-SIDE (the B205 precedent — documented
    // above; probe P2.4-P2.6).
    let cleanup_timer = set_timeout(CLEANUP_DELAY_MS);
    (cleanup_timer, idle_cleanup)
}

/// Clean-room port: the style-properties clearer
/// (`#clearStyleProperties`, `src/zen/library/ZenLibrary.mjs:396-401`,
/// Q1354 — size 6, private `#` → plain fn convention — B171): the
/// FOUR removeProperty calls in statement order — appContentWrapper
/// transform (:397), toastContainer transform (:398), gNavToolbox
/// transform (:399), gNavToolbox opacity (:400) — the property
/// literals VERBATIM. The ambient getters ride as legs: the TWO
/// lazy getters (the B179 modules lazy_getter_app_content /
/// lazy_getter_toast_container) and the bare chrome global
/// gNavToolbox (host-injected — the vertical_tabs wirings
/// precedent); gNavToolbox is ONE get + TWO removes (the stable
/// handle — modeling choice recorded). QUIRK (recorded NOT
/// fixed): the JS has NO null guard — a null element throws
/// TypeError (probe P3.5-P3.7); the port SKIPS the None legs (the
/// B133 no-throw-path discipline). Probe b237_probe.js P3.1-P3.7.
pub fn clear_style_properties(
    get_app_content_wrapper: impl FnOnce() -> Option<u64>,
    get_toast_container: impl FnOnce() -> Option<u64>,
    get_nav_toolbox: impl FnOnce() -> Option<u64>,
    mut remove_property: impl FnMut(u64, &'static str),
) {
    // JS :397 — lazy.appContentWrapper.style.removeProperty("transform");
    if let Some(el) = get_app_content_wrapper() {
        remove_property(el, "transform");
    }
    // JS :398 — lazy.toastContainer.style.removeProperty("transform");
    if let Some(el) = get_toast_container() {
        remove_property(el, "transform");
    }
    // JS :399-400 — gNavToolbox.style.removeProperty("transform");
    //     gNavToolbox.style.removeProperty("opacity"); — ONE get
    // (the stable host-injected handle), TWO removes.
    if let Some(el) = get_nav_toolbox() {
        remove_property(el, "transform");
        remove_property(el, "opacity");
    }
}

/// Clean-room port: the library-availability predicate
/// (`static get isAvailable`, `src/zen/library/ZenLibrary.mjs:505-510`,
/// Q1360 — size 6): the TWO ambient reads in operand order — the
/// VERBATIM pref id "zen.library.enabled" (:507 — the get_bool_pref
/// leg, the media enabled precedent) && !gZenVerticalTabsManager.
/// hidesTabsToolbar (:508 — the LAZY FnOnce leg, the split_view
/// can_split precedent — the SAME flag). QUIRK preserved (the &&
/// SHORT-CIRCUIT): pref false -> the hides leg NEVER runs (probe
/// P4.2). Probe b237_probe.js P4.1-P4.6.
pub fn is_available(
    get_bool_pref: impl FnOnce(&str) -> bool,
    hides_tabs_toolbar: impl FnOnce() -> bool,
) -> bool {
    // JS :506-509 — return (
    //     Services.prefs.getBoolPref("zen.library.enabled") &&
    //     !gZenVerticalTabsManager.hidesTabsToolbar
    //   );
    get_bool_pref("zen.library.enabled") && !hides_tabs_toolbar()
}
