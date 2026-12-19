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
