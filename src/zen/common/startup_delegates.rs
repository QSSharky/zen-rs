// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room `ZenStartup` delegation units (B010).
//!
//! Observed host: `src/zen/common/modules/ZenStartup.mjs` — the
//! `playWindowSweepAnimation` method (`:231-233`) is a thin delegation to the
//! imported free function `playWindowSweepAnimation` from `./ZenUpdates.mjs`
//! (import `:7`). The target
//! (`src/zen/common/modules/ZenUpdates.mjs:71`, `export async function
//! playWindowSweepAnimation()`) is a separate queue position: its body awaits
//! `gZenWorkspaces.promiseInitialized`, builds `#zen-update-animation` divs
//! and drives `requestIdleCallback` + `gReduceMotion` +
//! `gZenUIManager.motion.animate` — DOM/animation side, not modeled here (no
//! fabricated DOM). The delegation is modeled with its dispatch target
//! injected as `impl FnOnce` (closure-injection precedent: `send_notify`
//! B006, urlbar/toast family B008/B009). The async target yields a Promise
//! handle, forwarded verbatim with no then/await machinery, no event loop
//! (`promise` unit in `src/zen/mods/marketplace.rs:77-108`,
//! `ToastShowPromise` B009 precedent). No DOM, no FFI, no command execution,
//! no panic.
//!
//! B252 extension (2026-12-27): the sibling delegation
//! `createUpdateAnimation` (`ZenStartup.mjs:222-225`, Q0774) --
//! `checkForZenUpdates()` (:223, sync default import
//! `ZenUpdates.mjs:12`, the call DISCARDS its result) then
//! `return await createWindowUpdateAnimation()` (:224, async
//! named import `ZenUpdates.mjs:55`). Both callees are separate
//! queue positions (Q0826/Q0827, not ported yet) -- injected
//! as closure-injection seams; the async target yields its
//! Promise handle as the opaque `UpdateAnimationPromise`
//! carrier, forwarded verbatim with no then/await machinery
//! (the B010 pattern above).

/// Opaque carrier for the Promise handle of the target async
/// `playWindowSweepAnimation()`.
///
/// Observation: the target `export async function playWindowSweepAnimation()`
/// (`src/zen/common/modules/ZenUpdates.mjs:71`) is an async function — its
/// result is a `Promise` handle; the delegation `return
/// playWindowSweepAnimation();` (`ZenStartup.mjs:232`) returns it verbatim.
/// No handle internals are observed at this position and none are fabricated
/// — an opaque type marker only (same pattern as `ToastShowPromise` B009).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SweepAnimationPromise;

/// Clean-room `playWindowSweepAnimation()`. Original `src/zen/common/modules/ZenStartup.mjs:231-233` (Q0775,Q0703,Q2106)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn play_window_sweep_animation(
    play_window_sweep_animation: impl FnOnce() -> SweepAnimationPromise,
) -> SweepAnimationPromise {
    play_window_sweep_animation()
}

/// Opaque carrier for the Promise handle of the target async
/// `createWindowUpdateAnimation()`.
///
/// Observation: the target `export async function
/// createWindowUpdateAnimation()` (`src/zen/common/modules/
/// ZenUpdates.mjs:55`) is an async function -- its result is a
/// `Promise` handle; the delegation `return await
/// createWindowUpdateAnimation();` (`ZenStartup.mjs:224`)
/// unwraps that handle and the async method rewraps it --
/// UNOBSERVABLE at the seam level, so the handle is forwarded
/// verbatim with no then/await machinery, no event loop (the
/// `SweepAnimationPromise` B010 precedent, same house). The
/// target may also resolve EARLY (`ZenUpdates.mjs:61` bare
/// `return;` -- `Promise<undefined>`); no handle internals are
/// observed at this position and none are fabricated -- an
/// opaque type marker only (same pattern as `ToastShowPromise`
/// B009).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UpdateAnimationPromise;

/// Clean-room `createUpdateAnimation()`. Original `src/zen/common/modules/ZenStartup.mjs:222-225` (Q0774)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
///
/// The async private method `#createUpdateAnimation` is a thin
/// two-step delegation: `checkForZenUpdates()` (:223 -- sync
/// default import, `ZenUpdates.mjs:12`; the call DISCARDS its
/// result, fire-and-forget) then `return await
/// createWindowUpdateAnimation()` (:224 -- async named import,
/// `ZenUpdates.mjs:55`; the await on the opaque handle is
/// unobservable, forwarded verbatim). Both callees are separate
/// queue positions (Q0826/Q0827, NOT ported yet) -- injected as
/// the closure-injection seams (`send_notify` B006;
/// `play_window_sweep_animation` B010 -- same house). The seams
/// are `impl FnOnce` CONSUMED INSIDE the call: no `'static`
/// bound (unlike the B251 boxed-continuation seams). The JS
/// caller (:218 `this.#createUpdateAnimation();`) DISCARDS the
/// returned promise -- host-side timing, not modeled. No DOM,
/// no FFI, no command execution, no panic.
#[must_use]
pub fn create_update_animation(
    check_for_zen_updates: impl FnOnce(),
    create_window_update_animation: impl FnOnce() -> UpdateAnimationPromise,
) -> UpdateAnimationPromise {
    check_for_zen_updates();
    create_window_update_animation()
}
