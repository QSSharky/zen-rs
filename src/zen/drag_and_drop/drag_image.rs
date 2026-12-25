// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room port of `#makeDragImageNonEssential` (queue Q1086,
//! original `src/zen/drag-and-drop/ZenDragAndDrop.js:2211-2250`, size
//! 40). That DONE row's Rust host is a partial println-free mock —
//! `src/zen/window_drag/lib.rs:39` (the queue row's rust= column) AND
//! a second mock in `src/zen/drag_and_drop/lib.rs:90` (a
//! cross-module duplicate; both mocks LEFT UNTOUCHED — P4 drag-and-drop
//! decision 2026-12-16, common/Q0798 precedent: the port lives in the
//! function's OWN module, `zen/drag_and_drop/`, matching the JS file).
//!
//! Pure data in/out. Seam inventory: the draggedTab extraction
//! (`event.dataTransfer.mozGetDataAt(TAB_DROP_TYPE, 0)`), the
//! `ariaFocusableItems.find(isTab && !zen-essential) ?? draggedTab`
//! model choice (isTab = queue Q1022, R2 empty-original-mirror), the
//! XPCOM `getBoundsWithoutFlushing(model)` rect, the
//! `#dragImageClones(draggedTab)` list (queue Q1083 NOT_STARTED) and
//! the `originalDragImageArgs` spread all become inputs; the two
//! timers' effects become recorded outcomes. The 50 ms timer always
//! fires when scheduled (no cancel path in the function), so its
//! per-clone transition restore and the `updateDragImage` call are
//! recorded unconditionally behind the leading guard.
//!
//! Numeric fidelity: `rect.width + "px"` is JS string concatenation —
//! `js_px` models NaN ("NaNpx"), the infinities ("±Infinitypx") and -0
//! ("0px"; Rust Display would print "inf"/"-0"). The truncation length
//! `Math.floor(rect.width / 6)` feeds `String.slice(0, n)` — JS counts
//! UTF-16 code units (a non-BMP character is TWO units), so
//! `js_slice_utf16_prefix` models that; the float-to-usize cast
//! saturates exactly like the JS slice clamp (NaN → 0, negative → 0,
//! Infinity → the whole string).
//!
//! B209 adds the space-change refresh pair (same drag-image domain):
//! `#onSpaceChanged` (Q1043, `:744-752`) and `#_refreshDragImage`
//! (Q1045, `:789-798`) — the platform-guarded refresh legs. The Q1086
//! timer precedent carries over: effects recorded as outcomes,
//! scheduling host-side; the deferred fire-time guard rides the input
//! (the :792 comment — the drag may have ended over the two frames).

/// One clone entry of the `#dragImageClones` seam (Q1083 NOT_STARTED).
#[derive(Clone, Debug, PartialEq)]
pub struct DragCloneInput {
    /// `source.hasAttribute("zen-essential")` (the truncation gate)
    pub source_is_essential: bool,
    /// `tab.textLabel` exists
    pub tab_has_text_label: bool,
    /// `source.label` (the truncated string; only read when the gate passes)
    pub source_label: String,
}

/// One clone's modeled treatment inside the loop body (the 50 ms
/// timer's transition restore included — the timer iterates the same
/// clones).
#[derive(Clone, Debug, PartialEq)]
pub struct DragCloneUpdate {
    /// `tab.style.setProperty("transition", "none", "important")`
    pub transition_disabled_important: bool,
    /// `tab.removeAttribute("zen-essential")`
    pub essential_attribute_removed: bool,
    /// `tab.removeAttribute("pinned")`
    pub pinned_attribute_removed: bool,
    /// `tab.style.minWidth = tab.style.maxWidth = ""` and the height pair
    pub size_styles_reset: bool,
    /// `tab.style.transform = ""`
    pub transform_reset: bool,
    /// `wrapper.style.width = rect.width + "px"` (JS Number→String)
    pub wrapper_width_px: String,
    /// `wrapper.style.height = rect.height + "px"` (JS Number→String)
    pub wrapper_height_px: String,
    /// `source.label.slice(0, Math.floor(rect.width / 6))` — Some only
    /// when the source is essential AND the tab has a text label
    /// (None = the gate failed; UTF-16 units, see module docs)
    pub text_label_truncated_to: Option<String>,
    /// the 50 ms loop: `tab.style.transition = ""`
    pub transition_restored_by_timer: bool,
}

/// Modeled inputs of one `#makeDragImageNonEssential(event)` call.
#[derive(Clone, Debug, PartialEq)]
pub struct MakeDragImageInput {
    /// `this.#dragImageEssential` at entry (the leading guard)
    pub drag_image_essential: bool,
    /// `draggedTab.hasAttribute("zen-essential")` (the model choice)
    pub dragged_tab_has_essential_attr: bool,
    /// the `ariaFocusableItems.find(...)` result exists (None → the
    /// `?? draggedTab` fallback keeps the dragged tab as the model)
    pub fallback_tab_found: bool,
    /// `getBoundsWithoutFlushing(model).width` (XPCOM seam — the value
    /// depends on the model choice above, recorded out)
    pub bounds_width: f64,
    /// `getBoundsWithoutFlushing(model).height` (XPCOM seam)
    pub bounds_height: f64,
    /// `this.#dragImageClones(draggedTab)` (Q1083 NOT_STARTED seam)
    pub clones: Vec<DragCloneInput>,
    /// `this.originalDragImageArgs.length` (the spread into
    /// `dt.updateDragImage(...)` — the value itself is opaque)
    pub original_drag_image_args_len: usize,
}

/// Modeled outcome of one `#makeDragImageNonEssential` call.
#[derive(Clone, Debug, PartialEq)]
pub struct MakeDragImageUpdate {
    /// the leading `!dragImageEssential` guard returned early
    pub early_returned: bool,
    /// the guard passed: `this.#dragImageEssential = false` ran
    pub essential_flag_reset: bool,
    /// the model was the found non-essential fallback tab
    pub model_is_fallback_tab: bool,
    /// the model was the dragged tab (no essential attr, or the find
    /// returned null and the `??` kept the dragged tab)
    pub model_is_dragged_tab: bool,
    /// `clones.length` — the loop body ran this many times
    pub clones_processed: usize,
    /// the per-clone treatment records (same length as the input list)
    pub clone_updates: Vec<DragCloneUpdate>,
    /// the 50 ms timer ran: `dt.updateDragImage(...args)` (false when
    /// the early guard returned — the timer is never scheduled)
    pub drag_image_updated: bool,
    /// the spread argument count passthrough (0 when the timer did
    /// not run)
    pub original_args_len: usize,
}

/// JS `${value}px` for string concatenation: Number→String semantics —
/// NaN prints "NaN", the infinities "±Infinity" (Rust Display would
/// print "inf"), and -0 prints "0" (Rust would print "-0"). Finite
/// values print via Rust Display (the same shortest round-trip
/// decimal JS uses). Local copy — the house pattern keeps module
/// helpers private (welcome/selector_ops precedent; cp dedups names).
fn js_px(value: f64) -> String {
    if value.is_nan() {
        return "NaNpx".to_string();
    }
    if value.is_infinite() {
        return if value.is_sign_negative() {
            "-Infinitypx".to_string()
        } else {
            "Infinitypx".to_string()
        };
    }
    if value == 0.0 {
        return "0px".to_string();
    }
    format!("{}px", value)
}

/// JS `String.slice(0, units)` prefix semantics: the count is UTF-16
/// code units — a non-BMP character (surrogate pair) counts TWO and
/// is never split (a pair straddling the boundary is excluded whole).
fn js_slice_utf16_prefix(s: &str, units: usize) -> String {
    let mut taken = 0usize;
    let mut out = String::new();
    for ch in s.chars() {
        let width = if (ch as u32) > 0xFFFF { 2 } else { 1 };
        if taken + width > units {
            break;
        }
        out.push(ch);
        taken += width;
    }
    out
}

/// Clean-room `#makeDragImageNonEssential(event)`. Original
/// `ZenDragAndDrop.js:2211-2250`: the leading `#dragImageEssential`
/// guard (early return, then the flag resets to false); the model
/// choice (an essential dragged tab is measured by the FIRST
/// non-essential focusable tab, `?? draggedTab`); the XPCOM rect; the
/// per-clone body (transition off, attribute removals, size/transform
/// resets, the wrapper sized to the rect in px, the essential-source
/// label truncation to `floor(width / 6)` UTF-16 units); and the 50 ms
/// timer (per-clone transition restore + `updateDragImage` with the
/// spread original args). details: FUNCTIONS.md
/// (make_drag_image_non_essential).
#[must_use]
pub fn make_drag_image_non_essential(input: &MakeDragImageInput) -> MakeDragImageUpdate {
    // if (!this.#dragImageEssential) { return; }
    if !input.drag_image_essential {
        return MakeDragImageUpdate {
            early_returned: true,
            essential_flag_reset: false,
            model_is_fallback_tab: false,
            model_is_dragged_tab: false,
            clones_processed: 0,
            clone_updates: Vec::new(),
            drag_image_updated: false,
            original_args_len: 0,
        };
    }

    // this.#dragImageEssential = false;   (unconditional after the guard)

    // let model = draggedTab;
    // if (draggedTab.hasAttribute("zen-essential")) {
    //   model = ariaFocusableItems.find(isTab && !essential) ?? draggedTab;
    // }
    let model_is_fallback_tab = input.dragged_tab_has_essential_attr && input.fallback_tab_found;
    let model_is_dragged_tab = !model_is_fallback_tab;

    // const rect = window.windowUtils.getBoundsWithoutFlushing(model);
    let width_px = js_px(input.bounds_width);
    let height_px = js_px(input.bounds_height);
    // Math.floor(rect.width / 6) — NaN → 0 and negative → 0 via the
    // saturating cast (JS slice clamps the same way); Infinity → the
    // whole string (usize::MAX prefix = full label).
    let slice_units = (input.bounds_width / 6.0).floor() as usize;

    // const clones = this.#dragImageClones(draggedTab);   (Q1083 seam)
    // for (const { wrapper, tab, source } of clones) { ...unconditional body... }
    let clone_updates: Vec<DragCloneUpdate> = input
        .clones
        .iter()
        .map(|clone| {
            // if (source.hasAttribute("zen-essential") && tab.textLabel) {
            //   tab.textLabel.textContent = source.label.slice(0, floor(width / 6));
            // }
            let text_label_truncated_to = (clone.source_is_essential && clone.tab_has_text_label)
                .then(|| js_slice_utf16_prefix(&clone.source_label, slice_units));
            DragCloneUpdate {
                transition_disabled_important: true,
                essential_attribute_removed: true,
                pinned_attribute_removed: true,
                size_styles_reset: true,
                transform_reset: true,
                wrapper_width_px: width_px.clone(),
                wrapper_height_px: height_px.clone(),
                text_label_truncated_to,
                // the 50 ms loop over the same clones:
                transition_restored_by_timer: true,
            }
        })
        .collect();

    // setTimeout(() => {
    //   for (const { tab } of clones) { tab.style.transition = ""; }
    //   dt.updateDragImage(...this.originalDragImageArgs);
    // }, 50);   (always fires — no cancel path in the function)
    MakeDragImageUpdate {
        early_returned: false,
        essential_flag_reset: true,
        model_is_fallback_tab,
        model_is_dragged_tab,
        clones_processed: input.clones.len(),
        clone_updates,
        drag_image_updated: true,
        original_args_len: input.original_drag_image_args_len,
    }
}

/// Modeled input of one `#_refreshDragImage(dt)` inner-frame fire
/// (Q1045 — B209).
#[derive(Clone, Debug, PartialEq)]
pub struct RefreshDragImageInput {
    /// `this.originalDragImageArgs.length` — read at the INNER frame
    /// fire (DEFERRED: the :792 comment — «The drag may have ended
    /// over the two frames, clearing the image»; the host supplies the
    /// fire-time value. Q1086 precedent: the timer effect is RECORDED,
    /// the scheduling is host-side).
    pub original_drag_image_args_len_at_fire: usize,
}

/// Modeled outcome of one `#_refreshDragImage(dt)` inner-frame fire
/// (Q1045 — B209).
#[derive(Clone, Debug, PartialEq)]
pub struct RefreshDragImageUpdate {
    /// the inner guard passed: `dt.updateDragImage(...args)` ran
    pub drag_image_updated: bool,
    /// the spread argument count passthrough (0 when the guard
    /// failed — the Q1086 `original_args_len` precedent)
    pub original_args_len: usize,
}

/// Clean-room `#_refreshDragImage(dt)` — original
/// `ZenDragAndDrop.js:789-798` (Q1045 — B209). The double
/// `requestAnimationFrame` schedules the inner callback; the HOST
/// fires it after two frames (the Q1086 50 ms timer precedent — the
/// effect is recorded as an outcome, the scheduling is host-side).
/// The inner guard re-reads `this.originalDragImageArgs.length` at
/// FIRE time (the :792 deferred read — the drag may have ended over
/// the two frames, clearing the image); the port models the guarded
/// effect: a positive fire-time length means
/// `dt.updateDragImage(...args)` ran with the spread args.
#[must_use]
pub fn refresh_drag_image(input: &RefreshDragImageInput) -> RefreshDragImageUpdate {
    // JS: if (this.originalDragImageArgs.length) {
    //       dt.updateDragImage(...this.originalDragImageArgs);
    //     }
    let updated = input.original_drag_image_args_len_at_fire > 0;
    RefreshDragImageUpdate {
        drag_image_updated: updated,
        original_args_len: if updated {
            input.original_drag_image_args_len_at_fire
        } else {
            0
        },
    }
}

/// Clean-room `#onSpaceChanged(spaceChanged, dt)` — original
/// `ZenDragAndDrop.js:744-752` (Q1043 — B209). The platform guard
/// (`AppConstants.platform !== "macosx"` — the STRICT compare; the kbs
/// precedent probe P-T2: "macosx " with a trailing space reads
/// NON-mac) returns early; on macOS both legs run IN ORDER:
/// `_recolorDragImage(spaceChanged)` (Q1044 NOT_STARTED — the leg
/// rides the seam, the host wires it) and `_refreshDragImage(dt)`
/// (Q1045 — the SAME-batch port; the leg stays a seam because the
/// refresh input is the FIRE-time length — deferred, :792 — the port
/// cannot build it at call time). The handles ride as u64 (the
/// `is_essentials_promo` u64-handle precedent).
pub fn on_space_changed(
    space_changed: u64,
    dt: u64,
    platform: &str,
    recolor_leg: impl FnOnce(u64),
    refresh_leg: impl FnOnce(u64),
) {
    // JS: if (AppConstants.platform !== "macosx") { return; }
    if platform != "macosx" {
        return;
    }
    // JS: this._recolorDragImage(spaceChanged); (:750)
    recolor_leg(space_changed);
    // JS: this._refreshDragImage(dt); (:751)
    refresh_leg(dt);
}
