// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room `promiseInitialized` getter units (B010).
//!
//! Observed hosts: `src/zen/common/modules/ZenSessionStore.mjs` and
//! `src/zen/common/modules/ZenStartup.mjs` — both classes hold
//! `#initialized = Promise.withResolvers();` (`ZenSessionStore.mjs:8`,
//! `ZenStartup.mjs:18`) and expose the same one-member getter
//! `get promiseInitialized() { return this.#initialized.promise; }`
//! (`ZenSessionStore.mjs:17-19`, `ZenStartup.mjs:26-28`). No JS runtime
//! semantics are fabricated: no `Promise.withResolvers` machinery, no
//! then/await, no event loop (`promise` unit in
//! `src/zen/mods/marketplace.rs:77-108` and `ToastShowPromise` B009
//! precedent — the handle is read verbatim). No DOM, no FFI, no panic.

/// Opaque carrier for the Promise handle returned by the
/// `promiseInitialized` getter.
///
/// Observation: the getter `return this.#initialized.promise;`
/// (`ZenSessionStore.mjs:18`, `ZenStartup.mjs:27`) returns the `.promise`
/// member of the `Promise.withResolvers()` result verbatim. No handle
/// internals are observed at this position and none are fabricated — an
/// opaque type marker only (same pattern as `ToastShowPromise` B009).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InitializedPromise;

/// Opaque carrier for the observed `resolve` member of the resolvers object.
///
/// Observation: `resolve` is called at `ZenSessionStore.mjs:11`
/// (`SessionStore.promiseInitialized.then(() => this.#initialized.resolve());`)
/// and `ZenStartup.mjs:128` (`this.#initialized.resolve();`). It is a JS
/// function; its semantics are target-side and are not modeled here — an
/// opaque type marker only, kept so the carrier below reflects the full
/// observed member set of `#initialized`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InitializedResolve;

/// Carrier for the observed `#initialized = Promise.withResolvers()` object.
///
/// Observed members: `promise` (returned by the `promiseInitialized` getter,
/// `ZenSessionStore.mjs:18` / `ZenStartup.mjs:27`) and `resolve` (called at
/// `ZenSessionStore.mjs:11` / `ZenStartup.mjs:128`). Unknown: `reject` — part
/// of the `Promise.withResolvers()` result per the host API, but never touched
/// in either file, so it is not observed at these positions and is not
/// fabricated (recorded, not dropped). No other members are fabricated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InitializedResolvers {
    /// Observed member `promise` (the Promise handle).
    pub promise: InitializedPromise,
    /// Observed member `resolve` (the resolve function handle).
    pub resolve: InitializedResolve,
}

/// Clean-room `promiseInitialized` getter. Originals (identical shape, two classes) (Q0650,Q0657)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn promise_initialized(resolvers: &InitializedResolvers) -> InitializedPromise {
    resolvers.promise
}

// --- Q0754: init (ZenSessionStore.mjs:10) ---

/// Clean-room `init()`. Original `src/zen/common/modules/ZenSessionStore.mjs:10-12`
/// (Q0754 — size 3): `SessionStore.promiseInitialized.then(() =>
/// this.#initialized.resolve())` — the LAZY-resolve wiring: the `then`
/// registration takes a callback; the resolve fires ONLY when the
/// promise settles, NEVER eagerly (probe I2 — the never-settling
/// promise leaves resolve UNCALLED). ONE `then` registration per call
/// (probe I1); resolve EXACTLY ONCE per callback invocation (probe
/// I3); ZERO input surface, NO return (probe I4). NOTE — the
/// canonical name COLLIDES with the glance module's `init` (a
/// DIFFERENT free function — it reaches the zen level via the
/// glance glob): this port is NOT re-exported at the common level
/// (the ambiguous-glob warning lesson, B167) — reached via the full
/// module path `common::initialized_promise::init`, exactly as the
/// test binary and the audit attribution use. Probe b172_probe.js
/// I1–I4, P-I.
pub fn init<R>(promise_initialized_then: impl FnOnce(R), resolve: R)
where
    R: FnOnce(),
{
    // JS: SessionStore.promiseInitialized.then(() => this.#initialized.resolve());
    // (the arrow callback IS the resolve — the port forwards the
    // resolve function AS the `then` callback; the wrap adds no
    // observable behaviour — resolve fires ONLY when `then` calls
    // it, never eagerly)
    promise_initialized_then(resolve);
}
