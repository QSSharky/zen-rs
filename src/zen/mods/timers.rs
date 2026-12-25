// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
//! B206 — the «timer factories» family of ZenMods.mjs: `throttle`
//! (`src/zen/mods/ZenMods.mjs:383-394`, Q2017 — size 12) and
//! `debounce` (`:396-405`, Q2018 — size 10). Both are JS METHODS that
//! RETURN a listener closure (closure factories) with mutable timer
//! state; the Rust ports return `Box<dyn FnMut(u64)>` closure boxes
//! over an Rc/RefCell timer slot (the marketplace timeout_slot
//! precedent, marketplace.rs:150 + the warn_fn Rc-wrap precedent
//! :165/:563).
//!
//! DEAD-API note (throttle): `grep` over the whole original `src/`
//! tree found ZERO call sites of `gZenMods.throttle` /
//! `this.throttle` — the method is public-API dead code in the
//! original. The queue row Q2017 is NOT_STARTED and the port phase
//! ports every queue row as-is — the port rides the queue, the
//! absence of call sites is RECORDED here (nothing fabricated).
//!
//! CROSS-REFERENCE (Q0741): `src/zen/common/modules/ZenCommonUtils.mjs:200`
//! carries its OWN `throttle(f, delay)` — a TRAILING-edge body
//! (`let timer = 0;` + `clearTimeout(timer)` + `setTimeout(() =>
//! f.apply(this, args), delay)`) despite the NAME — it is a
//! debounce-shaped function under a throttle name. It stays
//! NOT_STARTED (separate family/batch); the shared canonical name is
//! disambiguated by the BODIES (leading null-guard vs trailing
//! clear) plus the R4 citation of this batch's tests (ZenMods.mjs:383).
//! The `actions.rs` `ZenCommonActions::throttle` MOCK METHOD
//! (signature `(f, delay)` — the Q0741 shape) is the stand-in for
//! that common-family function, marked «// Mocked» (the b52 rule) —
//! it is NOT a port precedent.
//!
//! NAMING: both ports are NON-FLAT (no mods-level re-export — the
//! mod.rs NOTE B206): the canonical name `throttle` is SHARED (the
//! actions.rs mock method + the Q0741 original row + this port —
//! the B242/twins spirit: an ambiguous canonical stays module-
//! scoped); `debounce` carries no twin, but the pair rides ONE
//! family scope for symmetry (the decision is recorded here).
//! Full paths: zen::mods::timers::throttle / ::debounce.
//!
//! HANDLE SEMANTICS (`(...args)` forwarding): the JS factories
//! return `(...args) => {...}` closures spreading the listener
//! arguments into `mainFunction(...args)`. The port closure takes
//! ONE `u64` argument handle per call — the rest-args forwarding
//! rides HOST-side (the B333 «...args rest host-side» precedent)
//! and the handle is the opaque per-call identity (the B202/B205
//! u64-identity precedent; the real debounce call site —
//! zen-settings.js:664 `gZenMods.debounce(event => {...}, 500)` —
//! passes a single DOM event). The marketplace `debounce_handler`
//! seam (marketplace.rs:508, wired at :1042 with the VERBATIM
//! DEBOUNCE_DELAY_MS=500) stays AS-IS — the integration phase may
//! wire it to this port later (the B242 form: wiring is a separate
//! phase; this batch does not touch any wiring).

use std::cell::RefCell;
use std::rc::Rc;

/// Clean-room port: the leading-edge throttle factory
/// (`throttle(mainFunction, delay)` — `src/zen/mods/ZenMods.mjs:383-394`,
/// Q2017 — size 12): `let timerFlag = null;` + the RETURNED closure
/// `(...args) => { if (timerFlag === null) { mainFunction(...args);
/// timerFlag = setTimeout(() => { timerFlag = null; }, delay); } }`.
///
/// Port shape: the factory returns `Box<dyn FnMut(u64)>` over an
/// Rc/RefCell timer slot (None mirrors `null` — the B238 family
/// semantics); `(...args)` forwarding rides the u64 handle
/// host-side (the B333/B202 precedents — the module doc).
///
/// Legs (probe b206_probe.js — PROBE_OK 26 checks, 0 fixes):
/// - the null-guard: an ARMED slot (Some) makes the call a NO-OP —
///   main is NOT re-executed and NO re-arm happens (P1.4/P1.5);
/// - order INSIDE the guard: `mainFunction(...args)` FIRST, THEN
///   `setTimeout` (P1 witnesses: the arm log carries the call that
///   ran main);
/// - the reset callback `() => { timerFlag = null; }` rides the
///   arm_timeout seam — the HOST fires it when the timer elapses;
///   the port-side callback only nulls the slot (P1.6: the reset
///   does NOT call main; P1.7: the next call after reset executes);
/// - the throttle NEVER calls clearTimeout (P1.11 — the stored id
///   is written but only ever read through the None-check; the id
///   VALUE is otherwise unused — recorded, not fixed);
/// - re-arm after a reset gets a FRESH handle from the seam (P1.10);
/// - `delay` passes through VERBATIM to the seam (P1.3 — the port
///   owns no delay constant; both call shapes pass the ms value).
///
/// Seam shapes: `arm_timeout(delay, callback) -> u64` (the
/// marketplace arm_timeout precedent, marketplace.rs:510 — the
/// handle is the JS setTimeout id; JS ids start at 1 — the
/// cancel_draft_timer EDGE note, space_routing.rs:185: a Some(0)
/// handle would be TRUTHY in the port while JS 0 is falsy — the
/// edge is unreachable host-side). The host timer semantics are
/// ASYNC — a synchronous-firing host would diverge (the reset
/// landing before the Some-assignment); recorded, unreachable.
pub fn throttle(
    mut main: impl FnMut(u64) + 'static,
    delay: u64,
    arm_timeout: impl Fn(u64, Box<dyn FnMut()>) -> u64 + 'static,
) -> Box<dyn FnMut(u64)> {
    // JS: let timerFlag = null; — the shared mutable slot
    // (the marketplace timeout_slot precedent, :150).
    let slot = Rc::new(RefCell::new(None::<u64>));
    // JS: return (...args) => {...} — the factory returns the
    // listener closure; the per-call argument rides the u64 handle
    // (module doc — the B333/B202 precedents).
    Box::new(move |handle: u64| {
        // JS: if (timerFlag === null) { — the leading-edge guard.
        let armed = slot.borrow().is_none();
        if armed {
            // JS: mainFunction(...args); — FIRST leg (the handle
            // IS the per-call argument identity host-side).
            main(handle);
            // JS: timerFlag = setTimeout(() => { timerFlag = null; },
            // delay); — SECOND leg: the reset callback nulls the
            // slot when the HOST fires it; the returned id lands in
            // the slot AFTER the arm returns (the JS evaluation
            // order).
            let slot_reset = Rc::clone(&slot);
            let id = arm_timeout(
                delay,
                Box::new(move || {
                    *slot_reset.borrow_mut() = None;
                }),
            );
            *slot.borrow_mut() = Some(id);
        }
    })
}

/// Clean-room port: the trailing-edge debounce factory
/// (`debounce(mainFunction, wait)` — `src/zen/mods/ZenMods.mjs:396-405`,
/// Q2018 — size 10): `let timerFlag;` + the RETURNED closure
/// `(...args) => { clearTimeout(timerFlag); timerFlag = setTimeout(()
/// { mainFunction(...args); }, wait); }`.
///
/// Port shape: the factory returns `Box<dyn FnMut(u64)>` over the
/// same Rc/RefCell slot; `main` is SHARED across the per-call timer
/// callbacks via Rc/RefCell (the marketplace warn_fn Rc-wrap
/// precedent, :165/:563 — each call schedules a FRESH callback
/// capturing the CURRENT handle).
///
/// Legs (probe b206_probe.js — PROBE_OK 26 checks):
/// - TRAILING edge: the call schedules ONLY — main runs when the
///   HOST fires the timer callback (P2.1/P2.2);
/// - the clear leg is PER-CALL and BEFORE the arm (P2.5
///   clear-before-set); the previous handle is CANCELLED — the
///   cleared callback never fires (P2.6/P2.9);
/// - QUIRK (recorded, NOT fixed): `let timerFlag;` declares WITHOUT
///   an initializer — the FIRST call passes `undefined` to
///   clearTimeout (JS calls it UNCONDITIONALLY — P2.4/P2.10; the
///   spec treats a non-number argument as a no-op). The port SKIPS
///   the leg on None (the marketplace timeout_slot guard precedent,
///   :160-162) — the divergence is UNOBSERVABLE (spec no-op);
/// - per-call capture: the callback fires main with the LATEST
///   call's handle (P2.8 — rapid-fire: the last args win, P2.14);
/// - `wait` passes through VERBATIM to the seam (P2.3 — the port
///   owns no wait constant; the real call site zen-settings.js:664
///   passes 500 — the marketplace DEBOUNCE_DELAY_MS sibling).
///
/// Seam shapes: `clear_timeout(id)` (the marketplace clear_timeout
/// precedent, :126 — Fn over the handle) + `arm_timeout(wait,
/// callback) -> u64` (the :510 precedent). Async host-timer
/// semantics as in throttle; the slot None mirrors the JS
/// `undefined` initial state (the B238 family).
pub fn debounce(
    main: impl FnMut(u64) + 'static,
    wait: u64,
    clear_timeout: impl Fn(u64) + 'static,
    arm_timeout: impl Fn(u64, Box<dyn FnMut()>) -> u64 + 'static,
) -> Box<dyn FnMut(u64)> {
    // JS: let timerFlag; — undefined until the first arm
    // (the None mirror; the B238 family semantics).
    let slot = Rc::new(RefCell::new(None::<u64>));
    // main is shared: every call schedules a FRESH callback that
    // borrows main when it fires (the marketplace warn_fn Rc-wrap
    // precedent — the callback outlives the call that scheduled it).
    let main_rc = Rc::new(RefCell::new(main));
    // JS: return (...args) => {...} — the per-call argument rides
    // the u64 handle (module doc).
    Box::new(move |handle: u64| {
        // JS: clearTimeout(timerFlag); — UNCONDITIONAL in JS; the
        // first call passes undefined (the spec no-op — the QUIRK
        // above). Port: None -> the leg is SKIPPED (the
        // marketplace guard precedent — unobservable divergence).
        let current = *slot.borrow();
        if let Some(id) = current {
            clear_timeout(id);
        }
        // JS: timerFlag = setTimeout(() => { mainFunction(...args); },
        // wait); — the callback body is PER-CALL (captures the
        // current handle; the (...args) forwarding rides the
        // host-side handle extraction).
        let main_cb = Rc::clone(&main_rc);
        let id = arm_timeout(
            wait,
            Box::new(move || {
                main_cb.borrow_mut()(handle);
            }),
        );
        *slot.borrow_mut() = Some(id);
    })
}
